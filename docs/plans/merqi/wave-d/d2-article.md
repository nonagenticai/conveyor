---
document: merqi/wave-d/d2-article
version: 1
status: draft
project: M8
owner: solution-architect
reviewer: SRO
review_date: 2027-01-15
subject: conveyor
tenant_role: A
tenant_slug: nonagentic
---

# Wave D D2 — one article through the blog pipeline

**Issue:** #3345 (Wave D pull-demand) · **Row:** D2 · **Status:** local definition,
live-pending · **Subject:** conveyor (tenant A, `nonagentic`).

The D2 acceptance row in [`V2-ROADMAP.md`](../V2-ROADMAP.md) § Wave D is **one article through
the blog pipeline (research → authoring → review → publish PR → merge-SHA verification)**. The
owner lifted the earlier deferral on 2026-12-22; the four blog blockers recorded in
[`campaigns.json`](campaigns.json) — #3250, #3273, #3274 and #3275 — are **CLOSED** (measured
2026-12-22; fix commits reachable from HEAD). This page is the local definition of the one
article row: the exact actions, workflows and sources that already exist in this repository, what
is absent, the closed blockers and the live clauses that remain **live-pending**. No live blog
run, publish PR, merge SHA, article URL, resync or citation is claimed here.

## What exists vs absent

**Exists (committed, offline):**

| Surface | Path |
|---|---|
| Blog action registry (38 `blog.*` actions) | [`docs/design/data/actions.json`](../../../design/data/actions.json) |
| Commissioning and claim | `crates/actions/src/blog_start.rs` (`blog.start`), `crates/actions/src/blog_commission.rs` (`blog.commission_check`) |
| Dossier, authoring and review actions | `crates/actions/src/blog/mod.rs` (`blog.dossier_*`, `blog.beat_slices`, `blog.framings_plan`, `blog.cores_compose`, `blog.check_merge_plan`, `blog.check_shape`, `blog.check`, `blog.claim_map`, `blog.review_*`) |
| Render, OG card, publish, PR status, retrieval verify | `crates/actions/src/blog/render.rs`, `og.rs`, `publish.rs`, `pr_status.rs`, `verify.rs`, `verify_start.rs` |
| Seeded article workflows | [`seed/processes/workflows/catalogue.yaml`](../../../../seed/processes/workflows/catalogue.yaml) — `blog.research`, `blog.divergent_authoring`, `blog.review` |
| Workflow builders | `crates/workflow/src/blog_research.rs`, `crates/workflow/src/blog.rs`, `crates/workflow/src/blog_review.rs` |
| Blog plan corpus | [`docs/plans/blog/00-INDEX.md`](../../blog/00-INDEX.md) — `B02` commissioning, `B03` research, `B05` authoring, `B06` review, `B07` publish and retrieval, `R05`/`R11` integration runs |
| Offline tests | `crates/actions/tests/blog_seam.rs` (`seam_runs_end_to_end`, `replay_is_byte_identical`), `blog_seam_variable.rs` (`research_lane_drives_eight_items_through_real_actions`, `review_lane_drives_six_verifiers_through_real_actions`), `blog_publish.rs` (`one_pr_no_merge`, `second_publish_adopts_pr`), `blog_pr_status.rs` (`pending_check_not_success`), `blog_verify_retrieval.rs` (`reads_merge_sha`, `retrieval_confirmed_after_merge`), `blog_review.rs`, `blog_review_fix.rs`, `blog_review_converge.rs`, `blog_og_render.rs` |
| Programme manifest | [`acceptance/programme/BLOG-PROGRAMME.toml`](../../../../acceptance/programme/BLOG-PROGRAMME.toml) with sha256 test pins in `docs/evidence/rework/BLOG-PROGRAMME/test-pins.json` |

Measured pre-existing defect at HEAD (2026-12-22, outside this definition's scope — blog code
and its pins are not edited here): `python3 scripts/check-blog-programme-gate.py --self-test`
exits 1 because `crates/actions/tests/blog_seam.rs` changed since the recorded pin
(`3dee95504cd9` vs `a2d5e2f93cd9`). This definition does not claim that self-test green.

**Absent / live-pending:**

- No live `blog.start`, `blog.research`, `blog.divergent_authoring`, `blog.review`,
  `blog.publish` or `blog.verify_retrieval` run has been started for this D2 article.
- No publish PR is opened or merged; no merge SHA, no page URL, no published article, no resync
  run id and no chat citation exist or are invented.
- No homepage `repository` row with a sealed write credential is configured by this local
  definition; `blog.start` leaves the run unconfigured and `blog.publish` refuses
  `publish_not_configured` without one.
- No live model-provider credential or spend authorisation is claimed for the authoring and
  review agents; no live care-bus site secret (`site.token`), knowledge source id, knowledge
  tenant id or chat widget key is claimed for `blog.verify_start` / `blog.verify_retrieval`.
- No person has approved the article's claims or merged its PR.

## Pipeline stages

| Stage | Id | Actions | Workflow | Sources |
|---|---|---|---|---|
| Research | D2.1 | `blog.start`, `blog.research_plan`, `blog.research_compose`, `blog.dossier_merge`, `blog.beat_slices` | `blog.research` | `crates/actions/src/blog_start.rs`, `crates/actions/src/blog/mod.rs`, `crates/workflow/src/blog_research.rs` |
| Authoring | D2.2 | `blog.framings_plan`, `blog.cores_compose`, `blog.check_merge_plan`, `blog.check_shape`, `blog.render`, `blog.og_render` | `blog.divergent_authoring` | `crates/actions/src/blog/mod.rs`, `crates/actions/src/blog/render.rs`, `crates/actions/src/blog/og.rs`, `crates/workflow/src/blog.rs` |
| Review | D2.3 | `blog.check`, `blog.claim_map`, `blog.review_plan`, `blog.review_converge`, `blog.review_target`, `blog.review_fix`, `blog.review_recheck`, `blog.review_certify` | `blog.review` | `crates/actions/src/blog/mod.rs`, `crates/workflow/src/blog_review.rs` |
| Publish PR | D2.4 | `blog.publish`, `blog.pr_status` | — | `crates/actions/src/blog/publish.rs`, `crates/actions/src/blog/pr_status.rs` |
| Merge-SHA verification | D2.5 | `blog.verify_start`, `blog.verify_retrieval` | — | `crates/actions/src/blog/verify_start.rs`, `crates/actions/src/blog/verify.rs` |

### D2.1 Research

`blog.start` (`crates/actions/src/blog_start.rs`) commissions one `docs/blog/BACKLOG.md` row:
it validates the brief (`claim`, `audience`, `word_target`, `rqs` pairs; refusal codes include
`brief_required`, `claim_empty`, `audience_required`, `word_target_required`, `pair_format`,
`vocab_unknown_audience`, `series_not_in_taxonomy`, `word_target_out_of_band`,
`vocab_unknown_stance`), freezes the pinned homepage `source_ref`, the publication date and the
cost budget, creates the article project (`BLOG-<ROW>-<SLUG>`), card and run, and stores the
`blog.brief` document; a non-seven-beat shape or over-cap claim batches returns `NEEDS-SPLIT`
instead of a run. The seeded `blog.research` workflow
([`B02`](../../blog/B02-commissioning-and-claim.md), [`B03`](../../blog/B03-research-and-evidence.md),
[`R07`](../../blog/R07-research-fanout.md)) runs `blog.research_plan`, one researcher per item,
`blog.research_compose`, `blog.dossier_merge` and `blog.beat_slices`, using the research actions
(`research.repo_snapshot`, `research.repo_read`, `research.web_capture`,
`research.artifact_lookup`, `research.media_search`) as tools; a typed unavailable is an open
question, never a substituted source.

### D2.2 Authoring

The seeded `blog.divergent_authoring` workflow
([`B05`](../../blog/B05-divergent-authoring.md), [`R06`](../../blog/R06-framings-fanout.md))
runs `blog.framings_plan` (1..=5 framing seeds; a sixth is `NEEDS-SPLIT` at the cap five), one
writer per framing producing only `claim`, `transfer`, `mechanism` and `frontier` argument cores,
`blog.cores_compose` (the N-core judge prompt budget), `blog.check_merge_plan` (refuses
`boundary_missing`, `falsifier_missing` or `no_qualifying_core`), `blog.check_shape` (the seven
beats `claim`, `classical`, `transfer`, `mechanism`, `evidence`, `frontier`, `action` in order;
3..=5 questions with answers ≤60 words; claim equals the manifest claim), `blog.render` (stores
the `blog-article` `text/html` document) and `blog.og_render` (stores the 1200×630 PNG card
document).

### D2.3 Review

The seeded `blog.review` workflow
([`B06`](../../blog/B06-review-and-validation.md), [`R08`](../../blog/R08-review-convergence.md))
runs `blog.check` (deterministic mechanical rows only; never tone), `blog.claim_map`
(claim/artefact join), `blog.review_plan`, `blog.review_converge` (one fresh verifier per
unresolved sentence), `blog.review_target`, `blog.review_fix` (touches only the failing
section), `blog.render`, `blog.check`, `blog.review_recheck` (bounded three attempts) and
`blog.review_certify`. The authoring run cannot certify its own article; `UNVERIFIABLE` is
recorded and never converted to `PASS`.

### D2.4 Publish PR

`blog.publish` (`crates/actions/src/blog/publish.rs`) turns the reviewed file plan into exactly
one branch `blog/<slug>`, one commit and one pull request. **It never merges** — the PR is the
human gate. The plan always carries the four artefacts `blog/<slug>.html`,
`docs/blog/research/<slug>.toml`, `assets/og/blog-<slug>.png` and a row edit to
`docs/blog/BACKLOG.md` (plus the figure set and the one `docs/blog/research-questions.md`
register edit when carried). A re-publish with the same snapshot SHA adopts the open PR
(`adopted=true`); a changed snapshot on an open PR is refused `409 adopted_plan_changed`, an
existing branch without that snapshot `branch_exists`, and a missing repository credential
`publish_not_configured`. `blog.pr_status` (`crates/actions/src/blog/pr_status.rs`) returns
`state`, `merged`, `merged_sha`, `head_sha` and each check's `conclusion`; an unfinished check
is `pending`, never `success`.

### D2.5 Merge-SHA verification

Verification is a **second run** after a person merges the PR
([`B07`](../../blog/B07-publish-and-retrieval.md), [`R11`](../../blog/R11-integration.md)).
`blog.verify_start` (`crates/actions/src/blog/verify_start.rs`) reads the PR through
`blog.pr_status`: any unfinished check yields `pending` and starts no verify; an unmerged PR
refuses `409 pr_not_merged`; a merged PR with checks finished starts `blog.verify_retrieval`
pinned to the GitHub-reported `merge_sha`. `blog.verify_retrieval`
(`crates/actions/src/blog/verify.rs`) reads the merged tree at that merge SHA — never the branch
head or the PR head — checks the four publish paths and `dist/sitemap.xml` at the canonical
`page_url`, fires the care-bus knowledge resync
(`POST /api/internal/knowledge/sources/{source_id}/resync`; 202 or 409 accepted) and stops
fire-and-stop returning `UNVERIFIED` with the run id; a later bounded re-query reads the run to
a terminal state and asks the site chat a question the article answers. Only a terminal-successful
resync and an answer that states this article's argument and cites this page produce `verified`
with `evidence_sha` equal to the merge SHA; a moved merge commit refuses `409 merge_sha_moved`.
The live fields require the https site origin `cust.nonagentic.ai`, chat origin
`chat.nonagentic.ai`, the sealed secret `site.token`, a `knowledge_source_id` UUID and a
`knowledge_tenant_id`.

## Dependencies

**Closed blockers (recorded in [`campaigns.json`](campaigns.json), fix commits reachable from
HEAD on 2026-12-22):**

| Issue | State | Fix | Commit | PR |
|---|---|---|---|---|
| #3250 | CLOSED | B-023 review cites a listed book source and repairs citation findings | `9ec118af28` | #3296 |
| #3273 | CLOSED | B-023 publication integrity — status/date grounding, process leaks and marker spacing | `ebc76a481f` | #3319 |
| #3274 | CLOSED | B-023 source identity, capture preservation and artefact integrity | `3f0a1ae6c6` | #3287 |
| #3275 | CLOSED | blog publish moves RQ status only on demonstrated or measured evidence | `79fceed790` | #3292 |

**Live-pending dependencies:** `#3164` (C-U6 published-model bindings), `#3337` (M-A tenant A
strategy + brand content package, the article's subject), and owner approval. At live switch-on
the run also needs the homepage `repository` row with a sealed write credential, live
model-provider credentials and spend, and the care-bus `site.token` secret, knowledge source id,
knowledge tenant id and chat widget key. All are recorded pending in `campaigns.json`
(`rows.D2.live_run`).

## Acceptance criteria

```gherkin
Feature: One article through the blog pipeline (Wave D D2)

  @verify=WVD2.1
  Scenario: The D2 local definition names one article through all five blog pipeline stages grounded in the repository
    Given the Wave D D2 local definition docs/plans/merqi/wave-d/d2-article.md and docs/plans/merqi/wave-d/campaigns.json
    When the offline harness checks the five stages, their actions, workflows, sources and closed blockers
    Then research, authoring, review, publish PR and merge-SHA verification map to actions present in docs/design/data/actions.json and their source declarations
    And the three seeded workflows blog.research, blog.divergent_authoring and blog.review exist
    And #3250, #3273, #3274 and #3275 are recorded CLOSED with their fix commits
    And every live clause is live-pending with no invented merge SHA
    Verify: `bash scripts/ci/tests/merqi_wave_d2_article.sh WVD2.1`

  @verify=WVD2.2
  Scenario: The D2 local definition is registered in campaigns.json, the README and the Roadmap D2 row without claiming a live run
    Given the D2 row in docs/plans/merqi/wave-d/campaigns.json, docs/plans/merqi/wave-d/README.md and docs/plans/merqi/V2-ROADMAP.md
    When the offline harness checks the registration and the live-pending fields
    Then campaigns.json records rows.D2 and the four closed blockers
    And the README and the V2-ROADMAP D2 row link d2-article.md and the WVD2.1 and WVD2.2 scenarios
    And live_run stays live-pending with claimed=false, owner approval pending and null merge SHA, PR number and published claims
    Verify: `bash scripts/ci/tests/merqi_wave_d2_article.sh WVD2.2`
```

## Live-pending

No live action, page, PR or merge exists for D2. Nothing here runs a live blog action, opens or
merges a PR, records a merge SHA, publishes an article, fires a knowledge resync or claims a
site-chat citation. Every live clause stays live-pending on `#3164`, `#3337` and owner approval.

## Verification

```bash
bash scripts/ci/tests/merqi_wave_d2_article.sh WVD2.1
bash scripts/ci/tests/merqi_wave_d2_article.sh WVD2.2
```

The harness is deterministic, offline and source-reading only (no network, clock, database or
compile); it prints `ok: WVD2.<n> ...` / `FAIL: WVD2.<n> ...` and exits 0/1/2.

## See also

- [`docs/plans/merqi/wave-d/README.md`](README.md) — Wave D readable index (D1, D2, D3, D5, D6)
- [`docs/plans/merqi/wave-d/campaigns.json`](campaigns.json) — machine-readable definitions
- [`docs/plans/merqi/V2-ROADMAP.md`](../V2-ROADMAP.md) — Wave D acceptance rows
- [`docs/plans/merqi/M8/tenant-a/README.md`](../M8/tenant-a/README.md) — M-A tenant A subject package (#3337)
- [`docs/plans/blog/00-INDEX.md`](../../blog/00-INDEX.md) — blog programme plans B01–B10, R01–R11
- [`docs/design/data/actions.json`](../../../design/data/actions.json) — action registry
- [`seed/processes/workflows/catalogue.yaml`](../../../../seed/processes/workflows/catalogue.yaml) — seeded blog workflows
