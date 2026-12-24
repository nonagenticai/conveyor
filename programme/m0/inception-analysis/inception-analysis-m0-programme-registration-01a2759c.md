---
document_id: "01a2759c-ef6c-7550-a98b-306740340064"
version: 1
title: "Inception analysis — M0 Programme registration"
project: "M0"
unit: "M0"
category: "inception-analysis"
published_at: "2026-12-14T17:48:27.817110+00:00"
---

# Inception analysis — M0 Programme registration

This is the increment-level current-state and reuse analysis. The project-level half is M1; M0's own
analysis output category is the method M1 follows (`M0/analysis-plan.md`, category
`inception-analysis`). Conveyor facts below are measured on `main@251640e2` and cited in
`M0/as-is-evidence-register.md`.

## Current state

**Measured in conveyor:**

- The programme holds 53 projects and tranches 0–13 (`seed/programme.json`,
  `seed/programme-definition.json`). There is no merqi project, plan or label before M0.
- The media executor group is absorbed: 14 `media.*` actions (`docs/design/data/actions.json`, #139).
- `analyse.*` has six actions: app, brand, content, report, site, video.
- `produce.script`, `produce.speech` and `decks.render` are registered; `youtube.*` has eight
  actions and `webscraper.*` two.
- The blueprint manifest type exists at `crates/produce/src/manifest.rs`; sixteen blueprints exist
  under `crates/produce/blueprints/`.
- `produce.still`, `produce.render` and `produce.qc` are **absent** (`actions.json`;
  `crates/actions/tests/registry.rs`).
- The Gemba Walk names Marketing and Sales as fixed staff roles but has no department room, route or
  destination; the Go-To-Market room is an honest gate; the walk spec is Proposed (`GEMBA-WALK-SPEC.md` §3, §4.1).

**Unverified (M1 re-measures):** the four applications — sales (Python/FastAPI, own PostgreSQL, no
frontend), marketing (FastAPI, pgvector, Redis, Celery, SvelteKit), growth (TypeScript Twenty BFF)
and the Twenty CRM fork. Recorded failure classes include payload-key disagreement, a
200-with-zero-bytes route, one licence token across three hops, automatic paid video and a missed
transcription service (`M0/as-is-evidence-register.md` §2).

## Reuse sources

| Source | State | What it gives | Question |
|---|---|---|---|
| `analyse.*` (6) | measured | brand/ICP, content, site, report, video analysis | which serve marketing/sales, at what cost? |
| `media.*` (14) | measured | rendering, audio, analysis executor group | which render paths move from the Studio stack? |
| `produce.script`, `produce.speech` | measured | script/storyline, speech | does the script path cover the Studio narrative flow? |
| `crates/produce` manifest + 16 blueprints | measured | blueprint vocabulary validated against actions | which blueprints become the deliverable types? |
| Cards, runs, procedures, approvals, documents, knowledge, memory | measured | the operating model | which objects are cards vs new aggregates? |
| `inference.*`, licences, billing, usage | measured | model access and metering | which actions are paid and must be gated? |
| w2v Studio stack | dispositioned | absorptions, outs and the remaining gap | see `05-W2V-ABSORPTION.md` and reuse map §2 |
| The four applications | unverified | pipeline, targeting, autonomy BFF, CRM facts | which surfaces are real, used and serve the objective? |

The full row-by-row table is `M0/reuse-and-dependency-map.md`.

## Build vs reuse

The owner's decision is **objective-first rebuild in conveyor** (programme brief §5 option 3; D4):

- The four applications are **read-only inputs**, not a baseline or runtime dependency; nothing is
  decommissioned and their behaviour is not a parity target.
- Reuse is retained only where it earns its place; the primitives above are reused, and M2 decides
  the new action families and tables.
- The w2v orchestrator and Studio SPA are **out**; their production capabilities are absorbed as
  conveyor actions, and their procedures convert to database-resident procedures and knowledge (D2).
- Rejected: do nothing; lift and shift (the behaviour is the thing distrusted); buy a suite.

The one open question is name-level: the M2 contract's `present_at_baseline` counts (`analyse.*: 9`,
`media.*: 19`) differ from M0's six and 14; M2 owns the live inventory.

## Risks

| Risk | Impact | Response |
|---|---|---|
| Current behaviour is not trustworthy | a ported feature may be broken or hallucinated | M1 keep/refactor/drop/reuse with evidence; signed drops |
| Old applications stay in service and drift | no retirement benefit can be claimed | input-only posture (D4); measure the conveyor flow on its own |
| Autonomy coverage is assumed | a governance gap ships unfilled | `M0/autonomy-governance-coverage.md`; M2 designs only a confirmed gap |
| Production gap underestimated | marketing/sales cannot produce or QC assets | M5A `produce.still`, M5B `produce.qc`; render deferred to M5V |
| Video/render assumed in scope | delivery waits on a missing capability | D10 external provider; CR-M5T-004 |
| Big design misses the mark | implementation starts wrong | fresh-agent validation and the owner's D6 decision |
