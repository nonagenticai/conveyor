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

# Wave D — pull-demand campaign definitions (D1, D3, D5, D6)

**Issue:** #3345 (marketing: Wave D pull-demand campaigns D1/D3/D5/D6; D2 blocked) · **Status:**
local definitions, live runs live-pending · **Subject:** conveyor (tenant A, `nonagentic`), the
committed M-A package [`tenant-a`](../M8/tenant-a/README.md).

This directory holds the machine-readable local campaign definitions for the Wave D pull-demand
rows that can be specified now. They name the exact conveyor actions, policy check and audit
surface for each row so the live runs are a switch-on once the published-model bindings (#3164),
the tenant A strategy + brand content set (#3337) and owner approval are in place. No live action
has run and no live state is claimed.

The machine-readable source is [`campaigns.json`](campaigns.json); this page is its readable
index. Every action named below exists in
[`docs/design/data/actions.json`](../../../design/data/actions.json); the audit table exists in
[`migrations/0001_platform.sql`](../../../../migrations/0001_platform.sql).

## Out of scope

- **D2 — article through the blog pipeline: OUT OF SCOPE.** Issue #3345 records D2 as blocked by
  **#3250** (B-023 blog review fix) and **#3273** (B-023 publication-integrity fix) and excludes
  it from this unit. Live state measured on 2026-12-22 with `gh issue view`: #3250 is **CLOSED**
  (2026-12-22T08:12Z) and #3273 is **CLOSED** (2026-12-22T09:39Z). D2 remains out of scope here;
  no blog file or blog action is touched.
- **D4 — lead qualification and handover: SHIPPED in #2916.** It is not redesigned or reopened
  here; its shipped steps (`lead.capture`, `lead.qualify`, `lead.handover`) are referenced by the
  D6 audit coverage only.

## Row definitions

| Row | Definition | Actions named | Live run |
|---|---|---|---|
| **D1** | One conveyor-owned page planned, published, verified and stored as a governed page document | `site.plan` → `site.publish` → `site.verify` → `documents.create` | live-pending: #3164, #3337, owner approval |
| **D3** | One asset produced and policy-checked | `produce.deck` (over `decks.render`), real invoke-boundary controls (no approval-policy gate; `produce.qc` omitted as incompatible) | live-pending: #3164, #3337, owner approval |
| **D5** | One diagnostics measurement tied to the campaign, closing publish → proof | `analyse.site` over the D1.4 `documents.create` document (supporting: `analyse.content`, `analyse.report`) | live-pending: #3164, #3337, owner approval |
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

### D3 — asset production plus its policy check

- **Chosen asset action:** `produce.deck` (a deck), the named deck primitive over `decks.render`
  (`crates/actions/src/deck.rs`). `produce.asset` is not chosen: M5T CR-M5T-004 retired it as an
  asset-search name (`docs/plans/merqi/M5T/tool-estate-spec.md` §3).
- **Policy check — truthful gap:** no `produce.*` or `decks.*` action declares an
  `approval_target`; `produce.deck` therefore is not gated at the invoke boundary
  (`ActionSpec.approval_target` is `None`, `crates/actions/src/spec.rs`). `approval_policies.get`
  for `produce.deck` returns `not_applicable`, and `approval_policies.set` refuses this
  non-destructive non-governed action (`crates/actions/src/control/policies.rs`). No approval
  policy gate exists for `produce.deck` yet; it is recorded as a gap, live-pending, not claimed
  enforced.
- **Real invoke-boundary controls:** the call still passes the declared `capabilities:write`
  scope, `enforce_seat_authority`, the tenant halt gate (`authority.halt_set` refuses every
  effect above `read` while halted) and the autonomy ceiling gate (`authority.autonomy` over
  `capability_autonomy` and programme/project `autonomy_ceiling` dials: `off` refuses,
  `assist`/`approval` require an approved approval, `automatic` proceeds; no ceiling set leaves
  the prior behaviour) (`crates/actions/src/invoke.rs`).
- **Output:** `produce.deck` returns `DeckRenderOut` (`format`, `media_type`, `bytes`, `sha256`,
  `pages`, `base64` or `document_id`) — no job id (`crates/actions/src/deck.rs`).
- **Omitted check:** `produce.qc` is not wired. It accepts only job UUIDs whose kind is
  `media.probe_video`, `media.analyze_video` or `media.analyze_audio`
  (`crates/actions/src/produce/qc.rs`); a deck output is not such a job, and no deck-output QC
  action exists. Recording `produce.qc` as a D3 step would be an unexecutable wiring.
- **Live run clause:** one asset produced through `produce.deck` (`decks.render`), subject to the
  real invoke-boundary controls above. **Status:** live-pending #3164, #3337 and owner approval.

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
measurement, writes an `action_invocation` row or reads the console audit.

## Verification

```bash
bash scripts/ci/tests/merqi_wave_d_campaigns.sh WVD.1
bash scripts/ci/tests/merqi_wave_d_campaigns.sh WVD.2
bash scripts/ci/tests/merqi_wave_d_campaigns.sh WVD.3
bash scripts/ci/tests/merqi_wave_d_campaigns.sh WVD.4
```

The harness is deterministic, offline and source-reading only (no network, clock, database or
compile); it prints `ok: WVD.<n> ...` / `FAIL: WVD.<n> ...` and exits 0/1/2.

## See also

- [`docs/plans/merqi/V2-ROADMAP.md`](../V2-ROADMAP.md) — Wave D rows D1–D6
- [`docs/plans/merqi/M8/strategy-capability.md`](../M8/strategy-capability.md) — M8 boundary and strategy + brand set
- [`docs/plans/merqi/M8/tenant-a/README.md`](../M8/tenant-a/README.md) — M-A tenant A subject package (#3337)
- [`docs/design/data/actions.json`](../../../design/data/actions.json) — action registry names
- [`migrations/0001_platform.sql`](../../../../migrations/0001_platform.sql) — `action_invocation` audit table
- [`apps/web/src/screens/audit.rs`](../../../../apps/web/src/screens/audit.rs) — console audit screen (`audit.list`)
