---
document_id: "01a2759b-5c20-76d9-a804-891370ecc311"
version: 1
title: "B10 — Programme governance, metrics and spec change control"
project: "BLOG-PROGRAMME"
unit: "B10"
category: "inception-analysis"
published_at: "2026-12-14T17:46:50.900605+00:00"
---

# B10 — Programme governance, metrics and spec change control

## Context

Owns BLOG-SPEC §1 (what the blog is for — the thesis and the audience contract), §16 (governance of
the spec) and the metric families those imply, and it is the home of the programme's measures,
research-question loop, tranche review and spec-version control. It does not author articles (B05),
fetch evidence (B03), run the review (B06) or publish (B07); it makes those areas countable and
change-controlled. Everything here is an aggregate over ledgers the other plans already write.

## Current state

**The read models exist; the article metrics do not.** `crates/store/src/metrics.rs` already derives
every figure from ledger rows at read time and stores none (D37, SPEC_V2 §7.5):

- `rework_totals_tx` — rework as `run.attempt > 1 OR an approval with status='rejected'`
  (`ReworkTotals`), returned as numerator and denominator, rate is the caller's division.
- `run_totals_tx` / `token_totals_tx` — run counts and `inference_call` tokens over a window.
- `gate_counts_tx` — per gate: `approved`, `rejected`, `decided`, `with_evidence`, `refused`
  (from `gate_refusal`), and decision latency. `record_gate_refusal_tx` writes the refusal row.
- `usage_by_level_tx` / `conveyor_cost_tx` / `usage_summary_tx` — token and money, inference from
  `commercial_price` over `inference_call`, tools from `TOOL_CALL_PRICE` over `tool_call`; every
  level recomputes, no stored roll-up.
- `tranche_rows_tx` — `programme_tranche` number/state plus the latest `programme_tranche_review`
  decision; `flow_tx` — WIP, throughput, cycle/lead/queue/block time from `card.moved` events.

What is **absent** and must be built: an article grain (cycle time per article, cost per *accepted*
article), a defect class (rework grouped by the failing checklist row — today a rejection carries no
checklist row), tranche throughput scoped to the blog programme, and any RQ-register or
spec-bundle check. `migrations/0051_tranche_review.sql` gives `programme_tranche_review`: append-only
`continue|pause|stop` with non-empty `evidence` jsonb and `version` — the record the tranche review
writes. `docs/plans/03-DELIVERY.md` supplies the issue content contract (baseline `main@<sha>`,
programme `Tranche`/`Brief` fields, per-scenario DoD) that the tranche review reads from the issue
ledger. BLOG-SPEC §13 is the 19-row per-article Definition of Done; each row is a defect class.

## Target design

**Measures are queries over `run`, `run_step`, `inference_call`, `tool_call` and `approval`.** A new
read action `blog.metrics` composes the existing store functions; it writes nothing.

| Measure | Derivation | Source rows |
|---|---|---|
| Cycle time per article | `flow_tx` over the article's card, created→done | `card`, `event` |
| Rework rate per defect class | `rework_totals_tx` grouped by the checklist row named in the rejection reason | `run`, `approval` |
| Cost per accepted article | `usage_by_level_tx(Project)` ÷ accepted cards; inference + tool | `inference_call`, `tool_call`, `run` |
| Gate refusal rate | `gate_counts_tx`: `refused / (decided + refused)` | `approval`, `gate_refusal` |
| Tranche throughput | `flow_tx(throughput)` scoped to the blog programme over the tranche window | `card`, `event`, `run` |

**Defect class is recorded, not inferred.** The review gate's rejection (`review.reject`, B06) carries
`checklist_row = "C1"…"C19"` in `approval.meta`; the per-class rework is a read-time join of the
`rework` runs to that code. Free-text rejection reasons stay allowed but do not enter the class rate.

**The six research questions are an event-based loop.** The register lives in the homepage repo
(B01 reads it at a pinned ref; B07 writes it). An RQ status may move only in a PR that publishes the
article carrying the evidence, and the register diff must cite that article's `@verify`-backed
evidence. B10 adds `blog.rq`, which refuses a register edit outside a publish PR and a status change
with no published article. The register update is part of the publish PR — never a separate edit.

**Tranche governance.** The blog tranche is one `programme_tranche` row (baseline from
`00-INDEX.md`: `main@d8bb574…`), exited only when every tranche article is at DoD with zero open
blockers and the register is consistent. A review is one `programme_tranche_review` row with
non-empty evidence. The programme office reads the roll-up: `tranche_rows_tx` + `blog.metrics`.

**Spec v1 governance.** The spec, taxonomy, `sources.toml` and role map are one versioned bundle at
one ref. A vocabulary change advances that version and migrates the corpus; adding a series, audience
or topic requires a `definition`; a rule an article needs is added to the spec before the article.
A check (`scripts/blog_check.py --spec-bundle`, homepage repo) refuses a taxonomy value with no
definition and an article using a label absent from the pinned bundle.

**Escalation and exception.** A failed gate is a `gate_refusal` row with its reason — never silently
retried. A waiver is an `approval` row for that gate with `meta.kind = "waiver"`, the waived rule and
an expiry, counted by `gate_counts_tx`; it never edits a checklist row, a scenario or a gate. A
waiver that cannot be counted is not a waiver.

## Critical assessment

- **Metrics are queries, not roll-ups.** No materialised metric table is added. A stored roll-up
  would drift from the ledger and become an opinion; D37 and SPEC_V2 §7.5 forbid it. The cost of
  this choice is query latency at read time — acceptable at pilot volume, revisitable only with a
  measured need, never as a default.
- **`program` project type is a stub.** Programme behaviour in conveyor is the
  `programme_tranche` / `programme_tranche_review` / benefit tables, not a project row. The blog
  tranche must be a real `programme_tranche` row; a `project.type = 'program'` field alone governs
  nothing. Confirm before any automation keys on it.
- **No cadence automation until the pilot's metrics are trustworthy.** Small-n rates (per defect
  class, per article cost) are noisy; a scheduled review or automatic roll-up would compute on
  noise and look authoritative. The pilot reads `blog.metrics` as queries; scheduling is a later,
  separate act with a trust threshold.
- **The defect class does not exist yet.** Rejections are free text today; the class rate is a join
  over prose until `review.reject` writes `checklist_row`. Standardise it before quoting the rate.
- **The RQ register and taxonomy are cross-repo.** B10 can check a publish PR's diff; it cannot own
  the homepage register. The check is a gate on the PR, not a conveyor table.
- **Migration naming drift.** `migrations/0051_tranche_review.sql` opens with a comment naming
  `0048_tranche_review.sql`. The file is authoritative; the header is stale and should be corrected
  rather than trusted.

## Tools and engine changes

- `blog.metrics` (read) — composes `flow_tx`, `rework_totals_tx`, `usage_by_level_tx`,
  `gate_counts_tx`, `tranche_rows_tx`; returns the five measures with their terms, writes nothing.
- `blog.rq` (check) — refuses a register edit outside a publish PR and a status change with no
  published article; reads the register at the pinned ref.
- `review.reject` (extend B06) — requires `checklist_row` in `approval.meta`.
- Waiver: reuse the approval writer with `meta.kind = "waiver"`; counted by `gate_counts_tx`. No new
  table.
- Tranche review: reuse the programme-manager tranche action writing `programme_tranche_review`.
- Spec bundle check: `scripts/blog_check.py --spec-bundle` (homepage repo; `to create`).

## Acceptance criteria

```gherkin
Feature: Programme governance for the blog programme

  @verify=B10.1
  Scenario: A metric is derived from the ledger, not asserted
    Given the blog programme's run, run_step, inference_call, tool_call and approval rows in a window
    When blog.metrics is read for that window
    Then cycle time per article, cost per accepted article and tranche throughput are aggregates over those rows
    And no metric row is written by the read

  @verify=B10.2
  Scenario: A research-question status moves only with a published article
    Given a research-question entry at status open
    When a change sets it to answered in a PR that does not publish the article carrying the evidence
    Then blog.rq refuses the change
    And the only accepted path is the publish PR that carries both the article and the register update

  @verify=B10.3
  Scenario: A failed gate is recorded and a waiver is counted, not hidden
    Given the review gate refuses an article on checklist row C4
    When the refusal is recorded and an exception is granted
    Then the refusal is a gate_refusal row with its reason
    And the waiver is an approval row for that gate with meta.kind waiver
    And both appear in gate_counts_tx, and no checklist row, scenario or gate is edited

  @verify=B10.4
  Scenario: Rework is measured per defect class
    Given review rejections whose approval.meta names a checklist row
    When rework is computed
    Then rework_totals_tx is grouped by that checklist row
    And no per-class counter is stored

  @verify=B10.5
  Scenario: The blog tranche review records a decision on evidence
    Given the blog tranche with its baseline ref and exit criteria
    When a tranche review is taken
    Then one programme_tranche_review row records continue, pause or stop with non-empty evidence
    And the programme office roll-up shows the tranche throughput beside it

  @verify=B10.6
  Scenario: A vocabulary change is versioned and migrates the corpus
    Given the spec, taxonomy, sources and role map as one bundle at one version
    When an author adds a series, audience or topic, or renames a label
    Then the bundle version advances together and the corpus is migrated
    And the new value carries a definition, and no article relies on a rule absent from the bundle

  @verify=B10.7
  Scenario: No cadence automation runs on untrustworthy pilot metrics
    Given the pilot's derived metrics are small-n and noisy
    When a scheduled tranche review or automatic roll-up is proposed
    Then it is refused until the metrics are adjudged trustworthy
    And the pilot reads them as queries only
```

Verify B10.1: crates/store/tests/blog_metrics.rs::metrics_derived_at_read (to create)
Verify B10.2: crates/store/tests/blog_metrics.rs::rq_status_requires_published_article (to create)
Verify B10.3: crates/store/tests/blog_metrics.rs::waiver_counted_refusal_recorded (to create)
Verify B10.4: crates/store/tests/blog_metrics.rs::rework_per_checklist_row (to create)
Verify B10.5: crates/store/tests/blog_metrics.rs::tranche_review_and_throughput (to create)
Verify B10.6: scripts/blog_check.py --spec-bundle (to create, homepage repo)
Verify B10.7: crates/store/tests/blog_metrics.rs::no_cadence_before_trust (to create)

## Reuse sources

- `crates/store/src/metrics.rs:rework_totals_tx` — rework as `run.attempt > 1` or a rejected
  approval, returned as numerator and denominator (`ReworkTotals`).
- `crates/store/src/metrics.rs:run_totals_tx`/`token_totals_tx` — run counts and `inference_call`
  tokens over a window.
- `crates/store/src/metrics.rs:gate_counts_tx` and `record_gate_refusal_tx` — per-gate
  `approved`/`rejected`/`decided`/`with_evidence`/`refused` plus decision latency, and the refusal
  row writer.
- `crates/store/src/metrics.rs:usage_by_level_tx`/`conveyor_cost_tx`/`usage_summary_tx` — token and
  money from `commercial_price` over `inference_call` and `TOOL_CALL_PRICE` over `tool_call`.
- `crates/store/src/metrics.rs:tranche_rows_tx` and `flow_tx` — `programme_tranche` number/state
  with the latest review decision, and WIP/throughput/cycle/lead/queue/block from `card.moved`.
- `migrations/0051_tranche_review.sql` — `programme_tranche_review`: append-only
  `continue|pause|stop` with non-empty `evidence` jsonb and `version`.
- `docs/plans/03-DELIVERY.md` — the issue content contract (baseline `main@<sha>`, programme
  `Tranche`/`Brief`, per-scenario DoD) the tranche review reads.
- The existing `review.reject` approval writer (B06) and programme-manager tranche action — extended
  with `checklist_row` and reused for the waiver `meta.kind = "waiver"` and the review row.

## Build vs reuse

| Need | Decision | Why |
|---|---|---|
| Article metrics | Build read action `blog.metrics` over the existing store functions | Queries write nothing; D37 and SPEC_V2 §7.5 forbid stored roll-ups |
| Defect class | Extend `review.reject` with `checklist_row` in `approval.meta` | The rejection row already exists; class is a read-time join, not a new table |
| Waiver | Reuse the approval writer with `meta.kind = "waiver"`, counted by `gate_counts_tx` | No new table; a waiver that cannot be counted is not a waiver |
| Tranche review | Reuse the programme-manager tranche action writing `programme_tranche_review` | The append-only table and action already exist |
| RQ loop | Build `blog.rq` as a gate on the publish PR; the register stays in the homepage repo | B10 can check a diff; it cannot own the cross-repo register |
| Spec bundle check | Build `scripts/blog_check.py --spec-bundle` in the homepage repo (to create) | Refuses an undefined taxonomy value and a label absent from the pinned bundle |
| Metric storage | Reject a materialised table or per-class counter | A stored roll-up drifts from the ledger and becomes an opinion |

## Risks

- **A stored roll-up drifting from the ledger.** Effect: the metric becomes an opinion and violates
  D37/SPEC_V2 §7.5. Mitigation: metrics stay read-time queries; the cost is query latency, accepted
  at pilot volume and revisitable only with a measured need.
- **Small-n rates read as authoritative.** Effect: per-defect-class and per-article cost are noisy.
  Mitigation: no scheduled review or automatic roll-up until the metrics are adjudged trustworthy;
  the pilot reads `blog.metrics` as queries only.
- **The defect class does not exist yet.** Effect: the class rate is a join over free-text prose
  until `review.reject` writes `checklist_row`. Mitigation: standardise the row before quoting the
  rate.
- **`project.type = 'program'` is a stub.** Effect: a project row alone governs nothing. Mitigation:
  the blog tranche must be a real `programme_tranche` row, confirmed before automation keys on it.
- **The RQ register and taxonomy are cross-repo.** Effect: B10 cannot own the homepage data.
  Mitigation: `blog.rq` is a gate on the publish PR, never a conveyor table.
- **Migration naming drift.** Effect: `migrations/0051_tranche_review.sql` opens with a comment
  naming `0048_tranche_review.sql`. Mitigation: treat the file as authoritative and correct the
  stale header.

## Dependencies

- **B01** — programme/delivery model; supplies the pinned RQ-register ref and the six questions.
- **B04** — dossier data model; the article↔RQ link and evidence the register check reads.
- **B06** — review checklist and the `review.reject` gate B10 extends with `checklist_row`.
- **B07** — publish PR; the only writer of the RQ register, so B10's `blog.rq` gates it.
- **Unit #1711** — inception unit; this plan is part of its deliverable.

## Out of scope

- Building or owning the RQ register, backlog or taxonomy (homepage repo; B01/B07).
- Authoring articles (B05), evidence acquisition (B03), the review itself (B06), publication (B07).
- A dashboard UI or scheduling/cadence automation.
- Materialised metric tables or any stored roll-up (forbidden by D37).
- Changing the spec's vocabulary — B10 governs changes, it does not make them.

## Open questions

- Does `project.type = 'program'` carry any behaviour, or only group rows? Settle before automation
  keys on it.
- Where exactly does the RQ register live and what are its stable ids? B01 pins the ref and format.
- Who may sign a waiver — the gate's approver or the owner — given the separation-of-duties rule?
- What trust threshold (n, window) ends "pilot" and permits the first cadence automation?
