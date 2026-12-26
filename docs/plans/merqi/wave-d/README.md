---
document: merqi/wave-d/README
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

# Wave D — pull-demand campaign definitions (D1, D2, D3, D5, D6)

**Issue:** #3345 (marketing: Wave D pull-demand campaigns D1/D3/D5/D6; D2 deferral later lifted)
· **Status:** local definitions, live runs live-pending · **Subject:** conveyor (tenant A,
`nonagentic`), the committed M-A package [`tenant-a`](../M8/tenant-a/README.md).

This directory holds the machine-readable local campaign definitions for the Wave D pull-demand
rows D1, D2, D3, D5 and D6. They name the exact conveyor actions, policy check and audit surface
for each row so the live runs are a switch-on once the published-model bindings (#3164), the
tenant A strategy + brand content set (#3337) and owner approval are in place. No live action has
run and no live state is claimed. The D2 article definition is recorded in
[`d2-article.md`](d2-article.md) and `campaigns.json` `rows.D2`.

The machine-readable source is [`campaigns.json`](campaigns.json); this page is its readable
index. Every action named below exists in
[`docs/design/data/actions.json`](../../../design/data/actions.json); the audit table exists in
[`migrations/0001_platform.sql`](../../../../migrations/0001_platform.sql).

## Out of scope

- **D2 — article through the blog pipeline: local definition recorded; deferral lifted.** Issue
  #3345 originally excluded D2 because the blog fixes blocked it: **#3250** (B-023 blog review
  fix), **#3273** (B-023 publication-integrity fix), **#3274** (B-023 source identity, capture
  preservation and artefact integrity) and **#3275** (blog publish moves RQ status only on
  demonstrated or measured evidence). Live state measured on 2026-12-22: all four are **CLOSED**
  (#3250 CLOSED 2026-12-22T08:12Z, #3273 CLOSED 2026-12-22T09:39Z; #3274 and #3275 merged via
  `3f0a1ae6c6` and `79fceed790`). The owner lifted the D2 deferral on 2026-12-22; D2's local
  definition is [`d2-article.md`](d2-article.md) and `campaigns.json` `rows.D2`, with scenarios
  `WVD2.1`–`WVD2.2`. No blog file, blog repository or blog action is touched, and no live blog
  run, PR, merge SHA or publication is claimed.
- **D4 — lead qualification and handover: SHIPPED in #2916.** It is not redesigned or reopened
  here; its shipped steps (`lead.capture`, `lead.qualify`, `lead.handover`) are referenced by the
  D6 audit coverage only.

## Row definitions

| Row | Definition | Actions named | Live run |
|---|---|---|---|
| **D1** | One conveyor-owned page planned, published, verified and stored as a governed page document | `site.plan` → `site.publish` → `site.verify` → `documents.create` | live-pending: #3164, #3337, owner approval |
| **D2** | One article through the blog pipeline (research → authoring → review → publish PR → merge-SHA verification) | `blog.start`, `blog.research_plan`, `blog.research_compose`, `blog.dossier_merge`, `blog.beat_slices`; `blog.framings_plan`, `blog.cores_compose`, `blog.check_merge_plan`, `blog.check_shape`, `blog.render`, `blog.og_render`; `blog.check`, `blog.claim_map`, `blog.review_plan`, `blog.review_converge`, `blog.review_target`, `blog.review_fix`, `blog.review_recheck`, `blog.review_certify`; `blog.publish`, `blog.pr_status`; `blog.verify_start`, `blog.verify_retrieval` | live-pending: #3164, #3337, owner approval |
| **D3** | One asset produced and policy-checked | `produce.deck` (over `decks.render`), locally built approval-policy gate and invoke-boundary controls, `produce.qc` deck-output QC (D3.2 over the stored `DeckRenderOut.document_id` through `deck_documents`) | live-pending: #3164, #3337, owner approval |
| **D5** | One diagnostics measurement tied to the campaign, closing publish → proof | `analyse.site` over the D1.4 `documents.create` document (supporting: `analyse.content`, `analyse.report`); campaign-scoped `campaign.diagnose` → `campaign.diagnostics_get`/`campaign.diagnostics_list` (`migrations/0255_campaign_diagnostics.sql`, local) | live-pending: #3164, #3337, owner approval |
| **D6** | Every step leaves an `action_invocation` row visible in the console audit | `action_invocation` row per non-replay invocation; console read `audit.list` on `/audit` (reads co-written `audit_event`) | live read-back live-pending: #3164, #3337, owner approval |

### D1 — page planning, publishing and verifying

- `site.plan` folds the canonical site snapshot into a deterministic plan and `plan_sha`
  (`crates/actions/src/site/plan.rs`).
- `site.publish` renders the plan into one deterministic branch and one pull request for the
  conveyor-owned page; it **never merges** — the PR is the human gate — and stores no conveyor
  document (`crates/actions/src/site/publish.rs`).
- `site.verify` fetches the live URL and asserts the rendered markers (`conveyor-plan-sha`,
  `conveyor-site`, `conveyor-route`, `conveyor-locale`, section `data-kind`); a missing marker
  fails (`crates/actions/src/site/verify.rs`).
- `documents.create` stores the governed page HTML as an active bytes-backed conveyor document
  (`content_type: text/html`, `content_base64`), returning `DocumentOut.id` and
  `DocumentOut.content_hash`; `analyse.site` reads that `document_id` through `fetch_bytes`,
  which requires an active document with `object_key` and `content_hash`
  (`crates/actions/src/documents/actions.rs`, `crates/actions/src/documents/mod.rs`).
- **Live run clause:** one conveyor-owned page planned with `site.plan`, published through
  `site.publish`, verified with `site.verify`, and stored as a governed HTML document through
  `documents.create` so D5 `analyse.site` reads its `document_id`. **Status:** live-pending
  #3164, #3337 and owner approval.

### D2 — one article through the blog pipeline

The full local definition is [`d2-article.md`](d2-article.md); the machine-readable stages are
`campaigns.json` `rows.D2`. One article (tenant A, conveyor) runs the five blog pipeline stages
already built in this repository:

- **Research** (`blog.research` workflow): `blog.start` commissions the row with a validated
  brief and frozen source ref, date and budget; `blog.research_plan`, one researcher per item,
  `blog.research_compose`, `blog.dossier_merge` and `blog.beat_slices` produce the dossier.
- **Authoring** (`blog.divergent_authoring` workflow): `blog.framings_plan` (1..=5),
  `blog.cores_compose`, `blog.check_merge_plan`, `blog.check_shape`, `blog.render` (stores the
  `blog-article` HTML document) and `blog.og_render` (1200×630 PNG).
- **Review** (`blog.review` workflow): `blog.check`, `blog.claim_map`, `blog.review_plan`,
  `blog.review_converge`, `blog.review_target`, `blog.review_fix`, `blog.review_recheck` and
  `blog.review_certify`; the writer cannot certify its own article.
- **Publish PR**: `blog.publish` creates one branch `blog/<slug>`, one commit and one pull
  request carrying the article HTML, research TOML, OG PNG and `docs/blog/BACKLOG.md` row edit;
  **it never merges** — the PR is the human gate. `blog.pr_status` reports merge state and check
  runs (unfinished checks are `pending`, never success).
- **Merge-SHA verification**: after a person merges, `blog.verify_start` reads the PR and
  refuses `409 pr_not_merged` until merged and checks finished; `blog.verify_retrieval` is the
  second run pinned to the merge SHA (never the branch or PR head), checks the four publish
  paths and `dist/sitemap.xml`, fires the knowledge resync fire-and-stop (`UNVERIFIED` until a
  terminal run and a site-chat citation of this page) and refuses `409 merge_sha_moved`.
- **Closed blockers:** #3250, #3273, #3274 and #3275 are CLOSED (fix commits `9ec118af28`,
  `ebc76a481f`, `3f0a1ae6c6`, `79fceed790`).
- **Live run clause:** one article through the full pipeline to a merged PR verified at its merge
  SHA. **Status:** live-pending #3164, #3337 and owner approval; no live run, PR, merge SHA or
  publication is claimed.

### D3 — asset production plus its policy check

- **Chosen asset action:** `produce.deck` (a deck), the named deck primitive over `decks.render`
  (`crates/actions/src/deck.rs`). `produce.asset` is not chosen: M5T CR-M5T-004 retired it as an
  asset-search name (`docs/plans/merqi/M5T/tool-estate-spec.md` §3).
- **Policy check — locally built (WP-M6, owner ruling 2026-12-22; live-pending):** `produce.deck`
  and `decks.render` now declare `approval_target` targets (`target_produce_deck` /
  `target_decks_render`, `crates/actions/src/deck.rs`) computing the canonical
  `deck/<format>/<sha256>` target from the typed input. `approval_policies.get` for either returns
  the tenant policy or the strict human-only default (`required`/`forbidden`/`human`), never
  `not_applicable`, and `approval_policies.set` records the tenant's decision
  (`crates/actions/src/control/policies.rs`). The handler enforces the gate before any output is
  returned or document stored: an approved approval for that exact target (distinct human
  approver) or an in-force earned `auto` waiver admits the call; otherwise it refuses with
  `403 approval_required`. This is locally built source only (no live approval row, decision or
  invocation is claimed); runtime/compile verdict is from PR #3449 CI (`b9b96f9849`), deployed 2026-12-25 and the live clause stays
  live-pending. **Consequence for shipped deck callers:** the blueprints and content stages
  whose steps invoke `decks.render` (e.g. `crates/produce/blueprints/*.json`,
  `seed/content-stages.json`, `crates/produce/src/film_plan.rs`) now need an approved approval
  for the computed target or an in-force earned waiver under the default human-only policy;
  tenant policy rows and the live runs remain live-pending, and the unit tests that exercise
  those workflows seed the earned waiver explicitly.
- **Real invoke-boundary controls:** the call still passes the declared `capabilities:write`
  scope, `enforce_seat_authority`, the tenant halt gate (`authority.halt_set` refuses every
  effect above `read` while halted) and the autonomy ceiling gate (`authority.autonomy` over
  `capability_autonomy` and programme/project `autonomy_ceiling` dials: `off` refuses,
  `assist`/`approval` require an approved approval, `automatic` proceeds; no ceiling set leaves
  the prior behaviour) (`crates/actions/src/invoke.rs`).
- **Output:** `produce.deck` returns `DeckRenderOut` (`format`, `media_type`, `bytes`, `sha256`,
  `pages`, `base64` or `document_id`) — no job id (`crates/actions/src/deck.rs`); request
  `as: "document"` so `document_id` is populated and can feed the QC step.
- **Deck-output QC — locally built (GTM G3):** step D3.2 `produce.qc` judges the stored deck
  document (`DeckRenderOut.document_id`) through the `deck_documents` input with
  `deck_requirements` (`min_slides`/`max_slides`, `QcDeckRequirements`). `produce.qc` supports
  the PPTX, POTX, PDF, PNG-ZIP and THMX deck output content types, derives the slide/page count
  from the stored bytes, returns `QcDeckEvidenceOut` in `QcOut.decks` with `document_id`,
  `content_type`, `bytes`, `slides` and `sha256`, and keeps its existing media-job input
  unchanged. A missing document or missing bytes is a 200 `evidence_unavailable` finding, a
  non-deck document is `unsupported_evidence`, and unmet slide requirements are
  `slides_below_min`/`slides_above_max` (an uncountable count is `not_measured`)
  (`crates/actions/src/produce/qc.rs`, `crates/actions/tests/deck_output_quality.rs`). A direct
  `produce.qc` invocation outside a procedure step also persists its verdict, findings and
  judged evidence in the append-only tenant-scoped `produce_qc_result` table
  (`migrations/0289_produce_qc_result.sql`, `crates/store/src/qc_read.rs`). Locally built source
  only; runtime/compile verdict from PR #3449 CI (`b9b96f9849`), deployed 2026-12-25 and the live clause stays live-pending.
- **Live run clause:** one asset produced through `produce.deck` (`decks.render`), subject to the
  real invoke-boundary controls above, and judged by `produce.qc` over the stored deck
  `document_id` (D3.2). **Status:** live-pending #3164, #3337 and owner approval.

### D5 — diagnostics measurement tied to the campaign

- **Measurement:** `analyse.site` produces a deterministic SEO diagnostic report (findings and
  scorecard) over the stored page document, recording the campaign intent on the report and its
  findings (`crates/actions/src/analysis/actions.rs`).
- **Input document:** `analyse.site.document_id` is the `DocumentOut.id` returned by step D1.4
  `documents.create`, an active bytes-backed stored page document with `object_key` and
  `content_hash`; the action reads it through `fetch_bytes` (`crates/actions/src/documents/actions.rs`).
- **Campaign tie:** the campaign created through `campaign.create` closes its `publish -> proof`
  chain from the D1 `site.publish` → `site.verify` proof and D1.4 stored page document to the D5
  `analyse.site` measurement. `analyse.content` and `analyse.report` are supporting diagnostics,
  not claimed here.
- **Campaign-scoped diagnostics — locally built:** `campaign.diagnose` records one append-only
  `campaign_diagnostic` row (`migrations/0255_campaign_diagnostics.sql`, RLS ENABLE + FORCE,
  tenant-composite FKs to `campaign` and `action_invocation`, append-only trigger, unique
  `(tenant_id, analyse_action_invocation_id)`), pinned to a required existing successful
  `analyse.*` action invocation (`action`, `input_hash`, `outcome = 'ok'` copied from the
  invocation row; a missing, foreign, failed or non-`analyse.*` invocation is refused before any
  row is written). The figures (`leads_count`, `consented_count`, `qualified_count`,
  `handovers_count`, `conversions`, `inference_calls`, `cost_usd`, `period_start`, `period_end`)
  are measured at read time from the tenant's lead, lead_qualification, lead_handover,
  sales_transition, inference_call and commercial_price rows over
  `[campaign.created_at, invocation.created_at)`; the caller supplies no metric or summary and
  the summary is the deterministic text derived from the measured figures
  (`crates/actions/src/campaign.rs`, `crates/store/src/campaign.rs`,
  `crates/actions/tests/campaign_diagnostics.rs`). Read back through `campaign.diagnostics_get`
  and `campaign.diagnostics_list`. Local source only: compiled-registry wiring is merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25; live state is pending; no live diagnostic row is claimed.
- **Live run clause:** one `analyse.*` diagnostics measurement tied to the campaign closing
  publish → proof. **Status:** live-pending #3164, #3337 and owner approval.

### D6 — every step in the console audit

- **Audit row:** each first (non-replay) call writes one `action_invocation` row
  (`migrations/0001_platform.sql` `action_invocation`: `id`, `tenant_id`, `actor_id`, `action`,
  `action_version`, `input_hash`, `idempotency_key`, `outcome`, `duration_ms`, `trace_id`,
  `created_at`, `updated_at`). A successful call writes it in the action's own transaction
  (`record_bookkeeping`); a refused, error or timeout call writes it in a fresh short transaction
  (`record_failure`) (`crates/actions/src/invoke.rs`). An idempotency replay writes no new row and
  returns the stored response.
- **Console audit:** the console Audit screen (`/audit`, `apps/web/src/screens/audit.rs`) reads
  `audit.list`, which reads `audit_event` (`crates/store/src/actions.rs`), co-written
  one-per-invocation with `action_invocation` by both `record_bookkeeping` and `record_failure`,
  not `action_invocation` directly. The screen shows one row per non-replay action invocation
  carrying actor, capability, effective mode, decision, effect and cost.
- **Steps covered:** every step of D1, D3 and D5 names its `action_invocation` row and
  `audit.list` visibility; the shipped D4 steps (`lead.capture`, `lead.qualify`, `lead.handover`)
  are listed as shipped in #2916.
- **Live read-back clause:** every step's `action_invocation` row read back through `audit.list`
  in the console audit. **Status:** live-pending #3164, #3337 and owner approval; zero live rows
  claimed.

## Live-pending

The live clauses are acceptance-blocked by **#3164** (C-U6 published-model bindings), depend on
the M-A subject package **#3337**, and require **owner approval**. Nothing here runs a live
action, publishes a page, stores a governed document, produces an asset, records a diagnostics
measurement, writes an `action_invocation` row, runs a live blog action, opens or merges a blog
PR, records a merge SHA or reads the console audit.

## Verification

```bash
bash scripts/ci/tests/merqi_wave_d_campaigns.sh WVD.1
bash scripts/ci/tests/merqi_wave_d_campaigns.sh WVD.2
bash scripts/ci/tests/merqi_wave_d_campaigns.sh WVD.3
bash scripts/ci/tests/merqi_wave_d_campaigns.sh WVD.4
bash scripts/ci/tests/merqi_wave_d2_article.sh WVD2.1
bash scripts/ci/tests/merqi_wave_d2_article.sh WVD2.2
bash scripts/ci/tests/merqi_campaign_diagnostics.sh CDIAG.1
bash scripts/ci/tests/merqi_campaign_diagnostics.sh CDIAG.2
bash scripts/ci/tests/merqi_campaign_diagnostics.sh CDIAG.3
```

The harness is deterministic, offline and source-reading only (no network, clock, database or
compile); it prints `ok: WVD.<n> ...` / `FAIL: WVD.<n> ...` and exits 0/1/2.

## See also

- [`docs/plans/merqi/wave-d/d2-article.md`](d2-article.md) — Wave D D2 local definition (one article through the blog pipeline)
- [`docs/plans/blog/00-INDEX.md`](../../blog/00-INDEX.md) — blog programme plans B01–B10, R01–R11
- [`docs/plans/merqi/V2-ROADMAP.md`](../V2-ROADMAP.md) — Wave D rows D1–D6
- [`docs/plans/merqi/M8/strategy-capability.md`](../M8/strategy-capability.md) — M8 boundary and strategy + brand set
- [`docs/plans/merqi/M8/tenant-a/README.md`](../M8/tenant-a/README.md) — M-A tenant A subject package (#3337)
- [`docs/design/data/actions.json`](../../../design/data/actions.json) — action registry names
- [`migrations/0001_platform.sql`](../../../../migrations/0001_platform.sql) — `action_invocation` audit table
- [`apps/web/src/screens/audit.rs`](../../../../apps/web/src/screens/audit.rs) — console audit screen (`audit.list`)
