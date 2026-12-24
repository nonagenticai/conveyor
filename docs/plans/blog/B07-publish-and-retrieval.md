# B07 — Publish and retrieval verification

## Context

Owns BLOG-SPEC §8 (retrieval discipline), §10 (sharing), §12 (naming and URLs) and §15 steps 7–9
(publish, share, confirm retrievability). This is where a reviewed article becomes one pull request
against the homepage repository, and where a merge is proved retrievable by the site chat. The
publish run and the retrieval-verification run are deliberately **two runs**: the first ends when the
PR exists; the second starts only after the PR is merged and is pinned to the merge SHA. Conveyor
never merges — the PR is the human gate (§15; `crates/actions/src/integrations/github.rs` has no
merge call by design).

## Current state

- **GitHub transport exists, bounded.** `crates/actions/src/integrations/github.rs` already
  implements the Git Data API sequence: `GitHub::branch_head`, `commit_tree`, `tree` (recursive),
  `create_blob`, `create_tree`, `create_commit`, `create_ref`, `open_pull`, and the adoption read
  `GitHub::list_pulls` (one page of 100, matched by the snapshot SHA in `PullSummary::body`,
  `PullHead`). The module header says **"Never merges."** There is **no** PR-get, **no** check-runs
  read, **no** ref-update, and **no** webhook/merge-event ingestion.
- **A publish is a job, not an action.** `crates/actions/src/publish.rs` defines
  `PUBLISH_KIND = "publish.design"`; `publish.start` enqueues that job with a dedupe key derived from
  the repository id, and `publish.status` reads it. That kind is repository/design-shaped, not a
  generic "commit these N files and open a PR".
- **Documents are first-class.** `crates/actions/src/documents/actions.rs` registers
  `documents.create`, `documents.compose`, `documents.get`, `documents.list`, `documents.download`,
  `documents.update`, `documents.report`; `crates/actions/src/documents/mod.rs` provides
  `require_complete`, `require_public_content` and `emit_document_event`; the store exposes
  `create_document_tx` / `write_document_revision_tx` (`crates/store/src/document.rs`). Binary
  documents are created through the same path.
- **`media.render_html` is a registered media kind** (`crates/actions/tests/registry.rs` lists it; the
  HTTP/MCP parity test invokes it with `{"html": "…"}`). Its output shape (bytes versus a document
  handle) is not yet pinned by a blog caller.
- **No `jobs.get` builtin.** The registry has `jobs.list`, `jobs.retry` and `coding_jobs.get`; there
  is no generic `jobs.get` for a conveyor job (B08 owns that gap).
- **The engine has no wall-clock cap; the agent loop does.** `crates/workflow/src/engine.rs` is the
  state machine (`Engine`, `advance`, loop publish cap); the 1200 s wall-clock ceiling is
  `crates/workflow/src/agent.rs:28` ("wall-clock ceiling for one loop, 1200 s since 2026-11-29").
- **The homepage Python is not conveyor's.** `make verify`, `scripts/build.py`,
  `scripts/blog_index.py` and the CI build run in GitHub on the homepage repository; conveyor does
  not run Python (§8, §15).

## Target design

Three new builtin actions, all under the `blog.` prefix, plus one platform read that B08 owns.

### `blog.og_render`

Input: the reviewed manifest fields that matter to the card (`title`, `claim`, `series`, `audience`,
`og_slug`) and a template reference. Composes the 1200×630 card **SVG** (title ≤ 60 chars, at most
three lines) and rasterises it through the workspace's in-tree renderer (`conveyor-render`, `usvg` +
`resvg`), then stores the PNG via `documents.create` as a binary document. Output: the document id
plus width/height, pinned to exactly 1200×630.

**Correction (B07 delivery).** The original design named `media.render_html`. That action enqueues a
media job (a browser pod) and cannot return a document id inside one synchronous action; awaiting it
would need B08's `jobs.get` and a poll, which the 1200 s loop ceiling forbids. The slice direction is
explicit that an in-tree rendering library is the reuse and no browser dependency is added, so the
card is rasterised by `conveyor-render`. The acceptance scenario below is corrected to match.

### `blog.publish`

Input: `repository_id`, `base` branch, and a **file plan** — an ordered list of
`{document_id, repo_path}` for the authored files plus a BACKLOG-row edit. The plan always carries
four artefacts:

- `blog/<slug>.html`
- `docs/blog/research/<slug>.toml`
- `assets/og/blog-<slug>.png`
- the `docs/blog/BACKLOG.md` row edit

It runs the existing transport sequence once: `branch_head(base)` → `commit_tree` → `tree`
(recursive) → one `create_blob` per changed file → `create_tree(base_tree, changes)` →
`create_commit` → `create_ref(branch)` → `open_pull`. Output: branch, commit SHA, PR number, PR URL,
and `adopted`. It **never** calls a merge. It is not `publish.design`; it composes that transport
directly under a blog-specific action so the file plan is explicit and auditable.

**Idempotent adoption.** Before opening, it calls `list_pulls` and matches the snapshot SHA carried
in the PR body (the #1158 adoption shape). If a matching open PR exists, it reuses that branch and PR
and returns `adopted=true`; a second publish of the same snapshot must not open a second PR. (A
changed plan on an already-open PR needs a ref update that the transport does not expose — see Open
questions.)

**Evidence and date integrity.** The article must begin with a `<!--build ... -->` manifest carrying
a parseable `published: YYYY-MM-DD` date; publish refuses `manifest_published_invalid` before any
transport call. A dossier artefact dated after `published` refuses `date_after_published`, and a
capture fetched after it refuses `date_after_published` (an unparseable date is
`capture_date_invalid` or `artefact_date_invalid`, never a skipped check). A capture URL that is a
repository document — GitHub blob/raw/tree/edit, a raw host, or a repository path — refuses
`source_capture_invalid`. When new captures are published, publish reads the base
`docs/blog/research/<slug>/web/index.json` at `base`, validates every existing row and its capture
file hash (and refuses a repository-document row or a post-`published` fetched date), preserves the
base capture files, and merges base rows with the new rows instead of overwriting the reviewed
captures.

**Publication date resolution.** `blog.start` freezes a planned `published` date in the run inputs,
but a run started from copied inputs can carry a stale date. The research hand-off
(`blog.beat_slices`) reports `latest_evidence_date`, the latest `YYYY-MM-DD` among the merged
dossier's artefact dates and the captures' `fetched_at` dates, and `blog.contract_build` advances
`published` and `updated` to it when the supplied planned date is earlier (preserving a later
explicit date). The contract stays pure and deterministic over its explicit inputs, and the manifest
publication date never precedes the evidence the run recorded, so a capture or artefact dated up to
the publication date publishes without weakening the `date_after_published` rule.

**Register edit.** A `docs/blog/research-questions.md` edit appends `` `<slug>` (<stance>) `` to
each RQ the article manifest declares. It rewrites the RQ `status:` line only when the manifest
`evidence:` is `demonstrated` or `measured` (`supports` → `supported`, `complicates` → `partial`,
`refutes` → `contradicted`; `context` leaves it unchanged). A `hypothesis` article records its
stance and article listing and leaves the existing status unchanged (BLOG-SPEC §13 row 7).

### `blog.pr_status`

Input: `repository_id`, `pr_number`. Output: `state` (open/closed), `merged`, `merged_sha`, and the
check runs with each `name`, `status` and `conclusion`. This needs two GitHub reads that do **not**
exist today — PR-get and check-runs — so it is a small B08 platform extension to the same transport.
An unfinished check is `pending`, never `success`.

### `blog.verify_retrieval`

A **second run**, started only after merge. Input: `merge_sha`, canonical page URL,
`knowledge_source_id`, tenant id. It:

1. Reads the **merged tree at `merge_sha`** (`commit_tree` + recursive `tree`) and asserts the four
   publish paths are present. It reads the merge commit, never a branch head or a PR head.
2. Fetches `dist/sitemap.xml` from the merged tree and asserts the canonical URL is present (a page
   served but absent from the sitemap is invisible to every later refresh, §8).
3. Calls `POST /api/internal/knowledge/sources/<id>/resync` with the service bearer and
   `X-Active-Tenant-Id`. **202 and 409 are success**; anything else fails. It then reads the resync
   run to a **terminal** state: a run still running/queued is `UNVERIFIED`, never a pass.
4. Asks the site chat a question the article answers and asserts the answer is this article's
   argument and its cited page is this page. The `faq_ask` response carries each cited document's URL
   under `sources[]`; the answer text renders `[1]`, not the URL (care-bus defect #113), so the check
   is the **cited content and the `sources[]` URL**, never a rendered link.

**Fire-and-stop.** Conveyor has no webhook trigger and the transport has no merge event, so nothing
here waits for GitHub to push a notification. `blog.verify_retrieval` fires the resync, records the
pending verification and stops; a later bounded re-query completes it. A parked run would sit on the
1200 s loop ceiling (`crates/workflow/src/agent.rs:28`) and fail typed.

**CI is the build.** The homepage `make verify` runs in GitHub; conveyor publishes authored source
and the OG card and never runs Python. The PR's check runs are the build gate; the merged tree's
`dist/` (sitemap, feed, page copy) is the homepage build's output.

## Critical assessment

- **No arbitrary-file commit+PR action exists.** `publish.design` is design-shaped; the Git Data
  methods are a transport, not an action. `blog.publish` must be written to map a file plan onto them.
  Without it, no code path turns a dossier-approved article into a PR.
- **No PR read, no check-run read.** `list_pulls` returns only open PRs (`state`, `body`, `head`,
  `url`). `blog.pr_status` therefore cannot report a merged SHA or a check conclusion today; both are
  absent from `github.rs`. This is the real reason B07 depends on B08.
- **No merge event, no webhook.** Conveyor learns of a merge only by asking. Verification is
  re-query, not push; any design that waits for an event parks a run against the 1200 s cap.
- **The 1200 s cap forces fire-and-stop.** `crates/workflow/src/agent.rs:28` caps one loop at 1200 s.
  A run that polls GitHub or the ingest run until done will hit it and fail typed; the design must
  split "fire resync" from "read terminal run".
- **`jobs.get` is absent.** Only `coding_jobs.get` and `jobs.list` exist. `blog.og_render` cannot
  follow a render job by a generic read; it needs a synchronous helper or B08's `jobs.get`.
- **`media.render_html` output is unproven for a blog caller.** No blog code invokes it, and its
  bytes-versus-handle output is not pinned. B07 must confirm it before `blog.og_render` is claimed
  complete.
- **Citation rendering is a care-bus gap.** `faq_ask` returns `sources[]` URLs, but answer assembly
  renders `[1]` and the customer channel strips markers (#113). Verify must inspect content plus
  `sources[]`, or it will "pass" an answer whose citation a reader cannot follow.
- **`dist/` is not conveyor's to produce.** If the homepage CI does not commit the built `dist/` onto
  the PR, §13 rule 10 ("`make verify` green, `dist/` committed") and B07's sitemap check cannot both
  hold. This is a homepage/CI contract, not something conveyor may fake by running Python.
- **Rejected:** a conveyor-side Python build; a conveyor merge call; a polling waiter; a second PR
  for the same article; claiming a URL rendering that care-bus does not yet do.

## Tools and engine changes

| Action / change | Inputs | Outputs | Owner |
|---|---|---|---|
| `blog.og_render` | manifest fields, template ref | PNG document id, width, height | B07 |
| `blog.publish` | repository_id, base, file plan | branch, commit SHA, PR number/URL, adopted | B07 |
| `blog.pr_status` | repository_id, pr_number | state, merged, merged_sha, checks[] | B07 |
| `blog.verify_retrieval` | merge_sha, page URL, source id, tenant | verified/unverified, evidence | B07 |
| GitHub PR-get read | repo, pr_number | PR state, `merged`, `merge_commit_sha` | B08 |
| GitHub check-runs read | repo, ref | check runs with conclusion | B08 |
| `jobs.get` | job id | job record | B08 |
| `media.render_html` contract | HTML | PNG bytes or document handle | B08 confirm |

All four blog actions are builtin Rust actions in `crates/actions/src/`; none runs a subprocess and
none runs Python.

## Acceptance criteria

```gherkin
Feature: Publish a reviewed article as one pull request and prove its retrieval after merge

  @verify=B07.1
  Scenario: The OG card is rendered and stored
    Given a reviewed manifest with title, claim, series, audience and og-slug
    When blog.og_render composes the 1200x630 card SVG and rasterises it through the in-tree resvg renderer
    Then it stores one PNG document and reports width 1200 and height 630
    And the card title is at most 60 characters over at most three lines
  Verify: `cargo test -p conveyor-actions --test blog_og_render -- stores_card_png` stores a PNG document with `width=1200, height=630` for a fixture manifest.

  @verify=B07.2
  Scenario: One branch, one commit, one pull request, no merge
    Given a reviewed file plan with the article HTML, research TOML, OG PNG and BACKLOG row edit
    When blog.publish runs against the homepage repository at the pinned base
    Then it creates exactly one branch, one commit and one pull request carrying all four paths
    And it returns the PR number and URL
    And it makes no merge call
  Verify: `cargo test -p conveyor-actions --test blog_publish -- one_pr_no_merge` sees one commit, all four paths in the tree, `state=open`, `merged=false`.

  @verify=B07.3
  Scenario: A second publish adopts the same pull request
    Given a first publish opened PR N for a snapshot
    When blog.publish runs again with the same snapshot
    Then it reports adopted=true with the same PR number and branch
    And the repository still has exactly one open PR for that branch
  Verify: `cargo test -p conveyor-actions --test blog_publish -- second_publish_adopts_pr` opens PR N once and returns `adopted=true, pr_number=N` on the second run.

  @verify=B07.4
  Scenario: PR status exposes merge state and check runs
    Given an open PR and its head SHA
    When blog.pr_status reads the PR and its check runs
    Then it returns state, merged, merged_sha and each check's conclusion
    And an unfinished check is reported as pending, never as success
  Verify: `cargo test -p conveyor-actions --test blog_pr_status -- pending_check_not_success` returns `merged=false`, `merged_sha=null`, and a check with `conclusion=pending`.

  @verify=B07.5
  Scenario: Verify is a second run pinned to the merge SHA
    Given PR N is merged and GitHub reports merge SHA M
    When blog.verify_retrieval starts
    Then it reads the merged tree at M, not the branch head or the PR head
    And it records M as the evidence SHA
  Verify: `cargo test -p conveyor-actions --test blog_verify_retrieval -- reads_merge_sha` reads commit M and reports `evidence_sha=M`.

  @verify=B07.6
  Scenario: An unmerged PR cannot verify and a non-terminal run is unverified
    Given PR N is open with no merge SHA
    When blog.verify_retrieval is asked to verify it
    Then it refuses with merged=false and no evidence SHA
    And when the resync run is still queued, the result is UNVERIFIED, never PASS
  Verify: `cargo test -p conveyor-actions --test blog_verify_retrieval -- unmerged_refused_queued_unverified` returns a refusal for the open PR and `UNVERIFIED` for a queued run.

  @verify=B07.7
  Scenario: Retrieval is confirmed end to end after merge
    Given merge SHA M, the canonical page URL, the site-blog source id and tenant
    When blog.verify_retrieval runs
    Then the merged tree at M contains the article, research TOML and OG PNG
    And dist/sitemap.xml at M contains the canonical URL
    And the resync POST returns 202 or 409
    And the resync run reaches a terminal state
    And the site chat answer states this article's argument and cites this page
    And the run fires and stops without waiting on the 1200 s loop ceiling
  Verify: `cargo test -p conveyor-actions --test blog_verify_retrieval -- retrieval_confirmed_after_merge` records `sitemap=present`, `resync=202|409`, `run=terminal`, `citation=this-page`, and returns without a parked wait.
```
Verify B07.1: `crates/actions/tests/blog_og_render.rs::stores_card_png`
Verify B07.2: `crates/actions/tests/blog_publish.rs::one_pr_no_merge`
Verify B07.3: `crates/actions/tests/blog_publish.rs::second_publish_adopts_pr`
Verify B07.4: `crates/actions/tests/blog_pr_status.rs::pending_check_not_success`
Verify B07.5: `crates/actions/tests/blog_verify_retrieval.rs::reads_merge_sha`
Verify B07.6: `crates/actions/tests/blog_verify_retrieval.rs::unmerged_refused_queued_unverified`
Verify B07.7: `crates/actions/tests/blog_verify_retrieval.rs::retrieval_confirmed_after_merge`

## Reuse sources

- `crates/actions/src/integrations/github.rs:GitHub::branch_head` / `commit_tree` / `tree` /
  `create_blob` / `create_tree` / `create_commit` / `create_ref` / `open_pull` — the bounded Git
  Data transport `blog.publish` composes once; the module header says **"Never merges."**
- `crates/actions/src/integrations/github.rs:GitHub::list_pulls` — the adoption read (one page of
  100, matched by the snapshot SHA in `PullSummary::body`), the #1158 adoption shape.
- `crates/actions/src/documents/actions.rs:documents.create` — stores the rendered OG card as a
  binary document; the same registration carries the typed document lifecycle.
- `crates/actions/src/media.rs:RENDER_HTML` (`media.render_html`) — the registered media kind the
  card HTML renders through; its bytes-versus-handle output is not yet pinned for a blog caller.
- `crates/actions/src/documents/mod.rs:require_complete` / `require_public_content` /
  `emit_document_event` and `crates/store/src/document.rs:create_document_tx` /
  `write_document_revision_tx` — the document store and events used for authored inputs and outputs.
- `crates/actions/src/publish.rs:PUBLISH_KIND` (`publish.design`) with `publish.start` /
  `publish.status` — the job-shaped publish precedent; `blog.publish` is a blog-specific action,
  not that kind.
- `crates/workflow/src/engine.rs:Engine::advance` and `crates/workflow/src/agent.rs:28` — the
  1200 s wall-clock loop ceiling that forces the fire-and-stop split.
- `crates/actions/src/handlers.rs:jobs.list` / `jobs.retry` and `coding_jobs.get` — the closest
  existing reads to the generic `jobs.get` B08 adds for awaiting a render.

## Build vs reuse

| Need | Decision | Why |
|---|---|---|
| Turn a file plan into one branch, commit and PR | Build `blog.publish` on the existing Git Data transport | `publish.design` is repository/design-shaped; the transport methods are a transport, not an action. |
| Adopt an existing PR for the same snapshot | Reuse `list_pulls` and match the snapshot SHA in the PR body | No PR-get or ref-update exists, so adoption is a read the transport already offers. |
| Render the 1200×630 OG card | Reuse `media.render_html` and `documents.create`; build `blog.og_render` as glue | The media kind is registered but no blog caller pins its output shape; B07 confirms it before completion. |
| Await a render job | Reuse B08's `jobs.get`, else a synchronous helper | No generic `jobs.get` exists; only `jobs.list` and `coding_jobs.get`. |
| Report merge state and check runs | Build on B08's GitHub `get_pull` and `check_runs` | `list_pulls` returns only open PRs; no merged SHA or check read is in `github.rs`. |
| Prove retrieval, including the citation | Reuse the knowledge resync route and `faq_ask` `sources[]` | The citation renderer is a care-bus gap (#113); verify reads content plus `sources[]` rather than changing it. |
| Build and serve the page, sitemap and `dist/` | Reuse the homepage CI (`make verify`, `scripts/build.py`) | Conveyor publishes source only; it must not run Python. |

## Risks

- **A run parks on the 1200 s cap.** Polling GitHub or the resync run until done fails typed at
  `crates/workflow/src/agent.rs:28`; mitigation is the fire-and-stop split — fire the resync, record
  the pending verification, complete it with a later bounded re-query.
- **A second publish opens a duplicate PR.** The same snapshot must not create two PRs; mitigation
  is the `list_pulls` match on the snapshot SHA in the PR body, returning `adopted=true`.
- **An adopted PR cannot take a changed plan.** `github.rs` has `create_ref` but no update-ref; the
  effect is a stale PR, and the mitigation is an open question — a transport extension or a
  closed-then-republish rule — resolved before publish is claimed complete.
- **`media.render_html` output is unproven for a blog caller.** If it returns bytes, an object
  handle or a document id, `blog.og_render` is synchronous or needs `jobs.get`; the mitigation is
  B08's contract confirmation before B07.1 is claimed.
- **The care-bus citation gap (#113) can make verify "pass".** Answer text renders `[1]`, not the
  URL, so a check on rendered links would pass an unfollowable citation; the mitigation is to check
  the cited content and the `sources[]` URL instead.
- **`dist/` may never reach the merged tree.** If homepage CI does not commit it, §13 rule 10 and
  the sitemap check cannot both hold; the mitigation is a homepage/CI contract, never a
  conveyor-side Python build.

## Dependencies

- **B01** (programme and delivery model): publish is a workflow step and a job, not a request.
- **B08** (engine enablers): `jobs.get`, GitHub PR-get, GitHub check-runs; confirm `media.render_html`
  output contract.
- **B09** (content contract): slug, canonical URL, sitemap/feed shape, the OG card template and the
  `assets/og/` naming.
- **B06** (review): publish only accepts a reviewed manifest and dossier.
- **B03/B04** (research): the research TOML path and contents come from the dossier.
- **B05** (authoring): the article HTML and its manifest.
- **Homepage repository CI**: `make verify`, `dist/` commit, resync job.
- **Unit**: #1711.

## Out of scope

- Merging a PR, or approving it on a human's behalf.
- Running Python, `make verify`, `scripts/build.py` or `scripts/blog_index.py` inside conveyor.
- Rendering figures and diagrams (B05/B09); creating or editing the `site-blog` source in care-bus.
- Changing the citation renderer (care-bus #113); the verify reads `sources[]` instead.
- Scheduled or webhook-driven verification; completion is a bounded re-query.
- Slug, taxonomy and role-map decisions (B09).

## Open questions

1. **How does `dist/` reach the merged tree?** If the homepage CI does not commit the built `dist/`
   onto the PR, §13 rule 10 and the sitemap check cannot both pass without conveyor running a build
   it must not run. Does the homepage have a bot/CI step that commits `dist/`?
2. **What is the resync run-status route?** §8 names the `POST …/resync` route but not the read that
   returns a terminal run. B07 needs the exact endpoint and fields.
3. **What does `media.render_html` return** — PNG bytes, an object handle, or a document id? The
   answer decides whether `blog.og_render` is synchronous or needs B08's `jobs.get`.
4. **Can an adopted PR take a changed plan?** `github.rs` has `create_ref` but no update-ref, so a
   changed file plan on an already-open PR may need a transport extension or a closed-then-republish
   rule.
5. **Which check-run names count as the build gate**, and does `make verify` surface as one check or
   several?
