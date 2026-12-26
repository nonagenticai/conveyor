---
document: content-production/issue-map
version: 1
status: active
owner: solution-architect
reviewer: SRO
review_date: 2027-01-15
category: project-plan
---

# CONTENT — Content production — Issue map

Baseline: `main@ea4b8d2f7b13cbe41121376be05b175c78f43eb6` (design PR #2927 merged), measured
2026-12-17. This map turns the CONTENT project plan (`docs/plans/content-production.md`) and
architecture design (`docs/plans/inception/CONTENT/02-architecture-design.md`) into the five
work-package issues #2941–#2945. The committed bodies under
`docs/plans/content-production/issues/` preserve the design baseline; the live GitHub issues are
the authoritative bodies and the queue records their current status.

- **Status:** active
- **Version:** 1
- **Author / date:** solution-architect / 2026-12-16
- **Reviewer / review date:** SRO / 2027-01-15
- **Related project:** CONTENT — Content production (proposed) · plan `docs/plans/content-production.md`
- **Rationale:** Freeze one build queue of at most five work-package issues that absorbs the frozen plan units U1–U17, REG1 and the channel additions CA1–CA5, maps every requirement R1–R20 and every draft scenario to a work package and architecture artefact, and records the adopted and related issues without duplicating them.
- **ADM phase / plateau:** Preliminary and A · PSA/HLD (proposed)
- **Links:** `docs/plans/content-production.md`; `docs/plans/inception/CONTENT/00-project-brief.md`; `docs/plans/inception/CONTENT/01-inception-analysis.md`; `docs/plans/inception/CONTENT/02-architecture-design.md`; `docs/architecture/content/manifest.json`; `docs/plans/content-production/issues/`

## Work packages

| WP | Title | Absorbed units | Dependencies | Issue draft | Live issue |
|---|---|---|---|---|---|
| WP1 | Content contract, evidence and corrections, plus project registration | U1, U2, U8, U9, REG1 | none | `issues/wp1-content-contract-evidence.md` | #2941 |
| WP2 | Figures, deterministic checks and shared multimedia assets | U5, U6, U7, CA4, CA5 | WP1 | `issues/wp2-figures-checks.md` | #2943 |
| WP3 | Browser QA report/gate and sandboxed build/verify | U10, U11, U12 | none | `issues/wp3-qa-build-verify.md` | #2942 |
| WP4 | Delivery adapters and governance (website, delivery lane, newsletter, video hand-off) | U4, U13, U14, CA1, CA2, CA3 | WP1, WP2, WP3 | `issues/wp4-delivery-adapters-governance.md` | #2944 |
| WP5 | Orchestration, roles, UI and end-to-end proof | U3, U15, U16, U17 | WP1, WP2, WP3, WP4 | `issues/wp5-orchestration-ui-proof.md` | #2945 |

## Split rationale

The `issue-create` rule splits a plan only when it contains genuinely independent deliverables that
cannot merge together (different acceptance, different deployment gate), at most five, with the
reason recorded here. A bounded group of related units is one delivery work package (owner
direction 2026-12-01): one package issue, one lane, one PR that closes the parent and every
absorbed unit. No further split of a WP is permitted without a recorded reason.

The five work packages separate surfaces whose acceptance or deployment gates genuinely differ:
the channel-neutral contract, evidence and registration core (WP1); figures, deterministic checks
and the shared multimedia/blog boundaries (WP2, which builds on WP1's contract); browser QA and
sandboxed build/verify (WP3), whose runner surfaces have their own acceptance and can start beside
WP1/WP2 (U11 needs U10 inside the issue); the channel-adapter and delivery-governance surface
(WP4), which consumes the gates from WP1–WP3; and orchestration, workbench UI and the end-to-end
proof (WP5), which requires the prior surfaces. Each WP's units are cohesive and file-disjoint
except the shared registry data (`docs/design/data/actions.json`, `served-spec.lock.json`,
registry/parity tests), which is sequenced through the WP order rather than split into parallel
issues.

## Adopted and related issues

Live-measured with `gh issue view` on 2026-12-17. Open related issues are adopted or referenced,
never duplicated; closed related issues are cited, not reopened. No `blocked-by` edge is invented.

| Issue | State | Title | Disposition in CONTENT |
|---|---|---|---|
| #2433 | open | storyboards: draft from brief, panel authoring, assets and snapshots | adopted by the video-input channel (CA2, WP4); referenced by the pack, not duplicated |
| #2738 | open | produce: timed film storyboards, chapter timelines and the persona-film plan | adopted/referenced by video-input (CA2, WP4); M5V hand-off |
| #2746 | open | produce: scene-to-action manifests, Gherkin feature authoring and derived readiness | adopted/referenced by video-input (CA2, WP4); M5V hand-off |
| #2742 | open | decks: theme tokens, Office .thmx/.potx export and persisted render | adopted by other multimedia (CA4, WP2); deck theme/export stays with #2742 |
| #2484 | open | analyse: named vlm and ocr actions consume the tenant registrations | referenced as content-analysis reuse (WP1, WP2, WP4); not duplicated |
| #2711 | open | media: the demo film — work package | referenced as a video-input neighbour (CA2, WP4); not duplicated |
| #2935 | open | produce: demo-film integration, verification and hardening — committed assets, film wiring, selector documents and verify-recording | adopted/referenced by the video-input channel and M5A film work; not duplicated |
| #2439 | open | projects: clone, draft, from-intent, child ordering and deliverable CRUD | referenced as a related platform surface (WP1, WP4, WP5); not duplicated |
| #2652 | closed | W1 — the page spec, the site inventory and the governed publish seam | W1 landed at #2707 (`55fa01c448`); extended by WP1 and WP4, not reimplemented |
| #2574 | closed | blog: one commissioned article runs research, authoring, review and the publish plan | blog pipeline landed; reused unchanged by WP2 (CA5) |
| #2779 | closed | roadmap: the merqi v2 studio roadmap on the existing rows and the M8 strategy + brand capability | precedent for the CONTENT row (ruling 31) and roadmap rulings 25/33 |
| #1290 | open | Programme backlog (rollup) | at GitHub's 100-sub-issue limit; not the CONTENT parent |
| #2955 | open | CONTENT — content production (rollup) | parent rollup for #2941–#2945 (linked as native sub-issues) |
| #2914 | closed | design: content production — project definition, architecture register and BDD build queue | closed by merged design PR #2927 (`ea4b8d2f7b`); design baseline for this queue |
| #2927 | merged | design: content production — project definition, architecture register and BDD build queue | merged design PR closing #2914 |
| #2941–#2945 | #2941 CLOSED; #2942–#2945 OPEN (measured 2026-12-25 with `gh issue view`) | CONTENT work packages WP1–WP5 | live build queue; statuses and `blocked-by` edges are tracked on the issues |

## Traceability

### Requirements to architecture artefacts, work packages and scenarios

Every frozen requirement R1–R20 maps to its architecture artefact keys or process from
`docs/plans/inception/CONTENT/02-architecture-design.md` § Requirements, its work package, and the
draft scenarios that verify it.

| Req | Requirement | WP | Architecture artefact(s) / process | Scenario(s) |
|---|---|---|---|---|
| R1 | Channel-neutral content spec schema `/2` extending W1 `site.page_spec/1`, closed typed blocks, channel/target refs, no raw HTML, `/1` legacy | WP1 | `solution_concept` (a_psa), `logical_data` (`do-content-spec`), `class_diagram` (c_hld-model), process `content-page-production` | `contentwp1.2` |
| R2 | `content.content_brief/1` names channel, audience, goals, claims/messages, caveats, i18n policy and target binding | WP1 | `solution_concept`, `logical_data` (`do-content-brief`), `class_diagram`, process `content-page-production` | `contentwp1.3` |
| R3 | `content.evidence_ledger/1` records pinned sources, claims, decisions and typed open questions | WP1 | `logical_data` (`do-evidence-ledger`), `class_diagram`, processes `content-review-correction`, `content-page-production` | `contentwp1.4` |
| R4 | Corrections take precedence through `supersedes` and `content.architecture_audit/1`; superseded/retracted claim refused | WP1 | `logical_data` (`do-architecture-audit`), `application_use_case` (`auc-revise-evidence`), process `content-review-correction` | `contentwp1.5` |
| R5 | Benchmark records normalise with paired counts via domain McNemar/paired-delta, caveats and comparability; misordered W/L/T refused | WP1 | `application_communication` (`app-content-core`), `logical_data`, `sequence_diagram` (c_hld-flow) | `contentwp1.6` |
| R6 | Pinned leaderboard snapshot records revision, CSV hash, hidden-row policy, visible stats/median and `official_rank: false`, reference-only caveats | WP1 | `logical_data` (leaderboard entry), `application_use_case` (`auc-ingest-evidence`), `application_communication` | `contentwp1.7` |
| R7 | `content.figure_plan/1` records source→render sha256, renderer version, data refs, alt, caption, dimensions; Mermaid→SVG, chart-from-ledger and HTML 2×/full-page renderers pinned and checked | WP2 | `logical_data` (`do-figure-plan`), `class_diagram`, `sequence_diagram`, process `content-page-production` | `contentwp2.1`, `contentwp2.2`, `contentwp2.3` |
| R8 | Deterministic checks gate public-safe copy, evidence/caveats, SEO/a11y + i18n policy, figure provenance and public repo/licence links | WP2 | `business_capability_map` (`cap-checks`), `application_use_case` (`auc-run-checks`), `process_application_realization`, process `content-review-correction` | `contentwp2.4`, `contentwp2.5`, `contentwp4.7` |
| R9 | Browser QA (`media.qa_page` runner) produces `content.qa_report/1` with viewport, overflow, console/network, asset, anchor, click-through and legibility checks, gates delivery on matching plan sha | WP3 | `application_communication` (`app-browser-qa`), `logical_data` (`do-qa-report`), `application_use_case` (`auc-record-qa`), process `content-page-production` | `contentwp3.1`, `contentwp3.2`, `contentwp3.3` |
| R10 | Sandboxed workspace build/verify runner runs only repository-admin configured profiles with no write token and no egress default, returns report and changed build outputs | WP3 | `application_communication` (`app-build-verify`), `process_application_realization`, `sequence_diagram`, process `content-page-production` | `contentwp3.4`, `contentwp3.5` |
| R11 | Git delivery lane claims a branch, commits content and build outputs with bounded non-forcing retry, opens one non-draft PR, never merges, reads status once, supports governed approval/cleanup | WP4 | `application_communication` (`app-git-lane`), `logical_data` (`do-delivery-record`), `process_application_realization`, process `content-page-production` | `contentwp4.4`, `contentwp4.5`, `contentwp4.6` |
| R12 | Fresh-agent roles use a versioned prompt/checklist pack; deterministic checks always block; model critique quotes findings with a bounded loop; separation of duties holds | WP5 | `business_capability_map` (`cap-orchestration`), `business_use_case`, `application_use_case`, process `content-review-correction` | `contentwp5.1`, `contentwp5.2`, `contentwp5.3` |
| R13 | Seeded content card type and workflow and workbench UI expose spec, checks, QA and delivery state through actions only | WP5 | `business_capability_map` (`cap-workbench`), `application_communication` (`app-workflow`), `application_use_case` (`auc-workbench`), process `content-page-production` | `contentwp5.2`, `contentwp5.4`, `contentwp5.5` |
| R14 | Versioned repo-native website adapter emits manifest/body/assets to the renderer repository beside W1's unchanged `site.publish_page` seam | WP4 | `application_communication` (`app-website-adapter`), `class_diagram`, `sequence_diagram`, process `content-page-production` | `contentwp4.1`, `contentwp4.2`, `contentwp4.3` |
| R15 | Blog programme actions, five typed tables, workflows and publish pattern reused unchanged | WP2 | `business_capability_map`, `solution_concept`, `application_communication` (unchanged blog boundary) | `contentwp2.7`, `contentwp2.8` |
| R16 | Newsletter issue spec, preview/QA and approval-gated send compose `email.send`, `email_suppression` and M4 consent with no new transport and no auto-send | WP4 | `application_communication` (`app-newsletter-gate`), `logical_data` (`do-newsletter-issue`), `sequence_diagram`, process `content-newsletter-issue` | `contentwp4.8`, `contentwp4.9` |
| R17 | Video-input pack hands off brief, script, storyboard, narration/VO, captions, asset manifest and timeline to M5V with no rendering action and adopts open storyboard/produce units | WP4 | `application_communication` (`app-video-handoff`), `logical_data` (`do-video-input-pack`), `application_use_case` (`auc-video-pack`), process `content-video-input-pack` | `contentwp4.10` |
| R18 | Stills, audio and decks share the figure/asset plan and checks; deck theme/export stays with #2742 | WP2 | `business_capability_map` (`cap-figures`), `logical_data` (`do-figure-plan`), process `content-page-production` | `contentwp2.6` |
| R19 | Proposed `CONTENT` row registered by the first build unit with pinned counts/coverage and an open unit, channel specifics on existing rows, no umbrella merqi row, open issues adopted not duplicated | WP1 | `project_context_diagram` (WP1), `business_capability_map`, `benefits_diagram`, `solution_concept` | `contentwp1.1` |
| R20 | Milestones deliver an M1 deterministic vertical slice, M2 orchestration/depth and M3 optional depth, proven by an end-to-end record | WP5 | `project_context_diagram` (WP1–WP5), `benefits_diagram`, `sequence_diagram`, process `content-page-production` | `contentwp5.6`, `contentwp5.7` |

### Draft scenarios to work package, part, requirement and Verify target

One row per scenario id in the five work-package bodies (listed without the tag prefix; the tag above each
`Scenario:` in the body is the `@verify` key).

| Scenario | WP | Part | Requirement(s) | Verify target |
|---|---|---|---|---|
| `contentwp1.1` | WP1 | P1 | R19 | `crates/store/tests/seed_programme.rs::content_project_registered` (to create) |
| `contentwp1.2` | WP1 | P2 | R1 | `crates/actions/tests/content_spec.rs::spec_v2_and_legacy_v1` (exists) |
| `contentwp1.3` | WP1 | P2 | R2 | `crates/actions/tests/content_spec.rs::content_brief_document` (exists) |
| `contentwp1.4` | WP1 | P3 | R3 | `crates/actions/tests/content_evidence.rs::ledger_ingest_pinned_and_absent` (exists) |
| `contentwp1.5` | WP1 | P3 | R4 | `crates/actions/tests/content_evidence.rs::ledger_trace_and_supersedes` (exists) |
| `contentwp1.6` | WP1 | P4 | R5 | `crates/actions/tests/content_benchmarks.rs::benchmark_record_paired_and_comparability` (exists) |
| `contentwp1.7` | WP1 | P4 | R6 | `crates/actions/tests/content_benchmarks.rs::leaderboard_snapshot_official_rank_false` (exists) |
| `contentwp2.1` | WP2 | P1 | R7 | `crates/actions/tests/media_content_render.rs::mermaid_and_html_render_extensions` (exists) |
| `contentwp2.2` | WP2 | P2 | R7 | `crates/actions/tests/content_figures.rs::chart_from_ledger_records_plan` (exists) |
| `contentwp2.3` | WP2 | P2 | R7 | `crates/actions/tests/content_figures.rs::provenance_freshness_svg_safety` (exists) |
| `contentwp2.4` | WP2 | P3 | R8 | `crates/actions/tests/content_checks.rs::copy_evidence_seo_link` (exists) |
| `contentwp2.5` | WP2 | P3 | R8 | `crates/actions/tests/content_checks.rs::clean_content_passes_with_checklist_version` (exists) |
| `contentwp2.6` | WP2 | P4 | R18 | `crates/actions/tests/content_multimedia_assets.rs::shared_asset_plan_and_checks` (exists) |
| `contentwp2.7` | WP2 | P4 | R15 | `crates/actions/tests/blog_publish.rs::one_pr_no_merge` (exists) |
| `contentwp2.8` | WP2 | P4 | R15 | `crates/actions/tests/blog_review.rs::b06_3_failed_review_is_counted_as_rework` (exists) |
| `contentwp3.1` | WP3 | P1 | R9 | `crates/actions/tests/content_qa.rs::qa_page_runner_viewport_matrix` (to create) |
| `contentwp3.2` | WP3 | P2 | R9 | `crates/actions/tests/content_qa.rs::qa_report_and_gate` (to create) |
| `contentwp3.3` | WP3 | P2 | R9 | `crates/actions/tests/content_qa.rs::qa_plan_sha_gate` (to create) |
| `contentwp3.4` | WP3 | P3 | R10 | `crates/actions/tests/content_build_verify.rs::sandbox_profile_only` (to create) |
| `contentwp3.5` | WP3 | P3 | R10 | `crates/actions/tests/content_build_verify.rs::report_and_changed_outputs` (to create) |
| `contentwp4.1` | WP4 | P1 | R14 | `crates/actions/tests/content_website_adapter.rs::manifest_body_assets_handoff` (exists) |
| `contentwp4.2` | WP4 | P1 | R14 | `crates/actions/tests/w1.rs::w1_publish_is_gated_and_versioned` (exists) |
| `contentwp4.3` | WP4 | P1 | R14 | `crates/actions/tests/content_website_adapter.rs::contract_fixture_pinned_commit` (exists) |
| `contentwp4.4` | WP4 | P2 | R11 | `crates/actions/tests/content_delivery.rs::commit_adopts_plan_bounded_retry` (exists) |
| `contentwp4.5` | WP4 | P2 | R11 | `crates/actions/tests/content_delivery.rs::build_verify_one_pr_no_merge` (exists) |
| `contentwp4.6` | WP4 | P2 | R11 | `crates/actions/tests/content_delivery.rs::status_approval_merge_cleanup` (exists) |
| `contentwp4.7` | WP4 | P2 | R8 | `crates/actions/tests/content_public_links.rs::public_non_fork_allowlisted` (exists) |
| `contentwp4.8` | WP4 | P3 | R16 | `crates/actions/tests/content_newsletter.rs::issue_preview_and_qa` (exists) |
| `contentwp4.9` | WP4 | P3 | R16 | `crates/actions/tests/content_newsletter.rs::approval_gated_send_no_transport` (exists) |
| `contentwp4.10` | WP4 | P4 | R17 | `crates/actions/tests/content_video_inputs.rs::pack_handoff_without_render` (exists) |
| `contentwp5.1` | WP5 | P1 | R12 | `crates/actions/tests/content_roles.rs::prompt_pack_and_fresh_roles` (to create) |
| `contentwp5.2` | WP5 | P2 | R12, R13 | `crates/actions/tests/content_workflow.rs::card_type_and_workflow_seeded` (to create) |
| `contentwp5.3` | WP5 | P2 | R12 | `crates/actions/tests/content_workflow.rs::bounded_loop_deterministic_block` (to create) |
| `contentwp5.4` | WP5 | P3 | R13 | `crates/actions/tests/content_workbench.rs::page_list_and_get_actions` (to create) |
| `contentwp5.5` | WP5 | P3 | R13 | `apps/web/e2e/content-workbench.spec.ts::renders_status_from_actions` (to create) |
| `contentwp5.6` | WP5 | P4 | R20 | `crates/actions/tests/content_e2e.rs::deterministic_vertical_slice` (to create) |
| `contentwp5.7` | WP5 | P4 | R20 | `crates/actions/tests/content_e2e.rs::orchestration_slice_proof` (to create) |

## Sequencing and registration

- **Creation gate.** Passed: design PR #2927 merged at `ea4b8d2f7b` closing #2914, and the five
  work-package issues #2941–#2945 were created with bodies re-pinned to that merge sha. The design
  documents (plan, inception brief/analysis/architecture design, this map, the model-backed register
  `docs/architecture/content/manifest.json` and the five draft bodies) resolve on `main`; the live
  issue bodies are authoritative for status and dependencies.
- **WP1 registration checklist.** WP1 carries the proposed `CONTENT` row registration: add the row
  to `seed/programme.json` (project count 71 → 72) and `seed/programme-definition.json`; update the
  four pinned count test files (`crates/actions/tests/programme_refresh.rs`,
  `crates/store/src/seed_programme.rs`, `crates/store/tests/seed_programme.rs`,
  `crates/store/tests/seed_runnability.rs`); add the planned `CONTENT` entry to
  `scripts/build-coverage.py` and regenerate the coverage and issues data; add the plan index row
  (`docs/plans/00-INDEX.md`) and inception README entry (`docs/plans/inception/README.md`); create
  the `CONTENT` label; and satisfy the open-unit rule in `docs/design/scripts/check-coverage.cjs`
  ("a non-built project has no open unit") by having the first build unit issue open in the same
  lane or before the registration lands (`python3 scripts/build-coverage.py --check` and
  `node docs/design/scripts/check-coverage.cjs`).
- **Rollup linkage.** The live CONTENT rollup is #2955; #2941–#2945 are linked as its native
  sub-issues (read back through GraphQL). #1290 is at its 100-sub-issue limit and is not the parent;
  #2415 is the tranche-15 rollup scoped to the w2v coverage units.
- **Registration order.** #2941 (WP1) and #2942 (WP3) were created first as the dependency-free
  units; WP1 registers the CONTENT row. Live `blocked-by` edges are: WP2 #2943 blocked by #2941;
  WP4 #2944 blocked by #2941, #2943, #2942; WP5 #2945 blocked by #2941, #2943, #2942, #2944.
- **One issue per WP.** No parallel issue is opened for the same WP; a defect found mid-flight is
  another commit on the WP's branch, and the whole WP closes in one PR.
- **Shared registry files.** `docs/design/data/actions.json`, `served-spec.lock.json` and the
  registry/parity tests are edited by every WP that adds an action or changes an input schema;
  they are sequenced through the WP order (WP1, WP3, WP2, WP4, WP5 by creation and merge order)
  rather than split across parallel issues for the same files.

## Draft bodies

The five work-package bodies are live on GitHub as #2941–#2945; the committed draft bodies pass
the offline contract preview (`python3 -I scripts/ci/board.py --contract-body <file>` → `the issue
content contract is complete`):

| Draft body | Work package | Live issue | Contract preview |
|---|---|---|---|
| `issues/wp1-content-contract-evidence.md` | WP1 | #2941 | `the issue content contract is complete` |
| `issues/wp2-figures-checks.md` | WP2 | #2943 | `the issue content contract is complete` |
| `issues/wp3-qa-build-verify.md` | WP3 | #2942 | `the issue content contract is complete` |
| `issues/wp4-delivery-adapters-governance.md` | WP4 | #2944 | `the issue content contract is complete` |
| `issues/wp5-orchestration-ui-proof.md` | WP5 | #2945 | `the issue content contract is complete` |
