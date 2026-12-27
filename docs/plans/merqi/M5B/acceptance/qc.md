---
document: merqi/M5B/acceptance/qc
version: 1
status: draft
project: M5B
category: acceptance
owner: solution-architect
reviewer: programme-architect
review_date: 2027-01-15
---

# M5B acceptance — the QC action is registered and records findings (M5B.1; GTM G3)

Status: acceptance verify record authored from existing repository evidence plus the local
`campaign.qc_findings_get` read model that makes recorded `produce.qc` verdicts and findings
reachable from the campaign record, the deck-output QC input on `produce.qc` and the direct
invocation result read model (local source; compile and runtime verdict is from PR #3449 CI (`b9b96f9849`), deployed 2026-12-25). No live QC run or live campaign-record read-back is
claimed; every live clause is marked live-pending.

## Scenario (M5B.1)

From `docs/plans/merqi/M0/briefs/M5B-content-analysis.md`:

> **M5B.1 — the QC action is registered and records findings.** Given a produced asset and the QC
> criteria, when `produce.qc` runs, then the QC findings are recorded against the asset, and the
> result is reachable from the campaign record.

## User story

As a campaign owner, I want the recorded `produce.qc` verdicts and findings of my campaign's runs
and direct invocations read back from the campaign record with the linkage stated honestly, so that
a QC fail is visible against the campaign without inventing a linkage the records do not hold.

## Gherkin acceptance criteria (local read model)

```gherkin
Feature: QC findings are reachable from the campaign record

  @verify=CPERF.3
  Scenario: produce.qc verdicts and findings are read back through the campaign project runs
    Given a campaign anchored to a project with a produce.qc run_step carrying a verdict and
      findings
    When campaign.qc_findings_get runs with the campaign id
    Then the recorded verdict, findings and evidence are returned with the linkage basis
      campaign.project_id = run.project_id and run_step.action = 'produce.qc'
    And the source is marked unmeasured with its reason when the campaign has no project anchor
      or no produce.qc run_step exists
    And a direct produce.qc invocation outside a procedure run is persisted in the
      produce_qc_result table and returned by the qc_read read model with the same
      verdict/findings/evidence/decks shape
    And the input schema is closed to campaign_id and foreign campaigns are refused 404

  @verify=G3-DECK-QC
  Scenario: produce.qc judges a stored deck output against slide requirements
    Given a stored deck document produced by produce.deck (as document), decks.render or
      media.generate_deck
    When produce.qc runs with deck_documents and deck_requirements
    Then the deck content type, byte length, sha256 and slide/page count are judged and returned
      in QcDeckEvidenceOut with a verdict of pass or fail
    And a missing document or non-deck content type is a 200 fail with evidence_unavailable or
      unsupported_evidence
    And a slide requirement that is unmet is slides_below_min or slides_above_max, and an
      uncountable slide count is not_measured
```

## Design grounded in the repository

- **`produce.qc` is a registered internal action and its judging is deterministic.**
  `crates/actions/src/produce/qc.rs` registers `produce.qc` (`kind: internal`, scope
  `jobs:read`, idempotent, 30,000 ms, `effect: read`, tenancy tenant). For media it takes 1–32
  media job ids whose latest runner attempt reported evidence (kinds `media.probe_video`,
  `media.analyze_video`, `media.analyze_audio`, statuses `reported`/`succeeded`) and optional
  requirements (`min_duration_s`, `max_duration_s`, `width`, `height`, `require_audio`). A
  missing/non-reported attempt is a 200 finding `evidence_unavailable`; a non-media job kind is
  `unsupported_evidence`. The pure judge in `crates/produce/src/qc.rs` checks duration, width,
  height and audio in a fixed order; a required measure that was not measured is a `not_measured`
  finding, so silence is not a pass.
- **Deck-output QC is wired through the same action (GTM G3).** `produce.qc` accepts
  `deck_documents: Vec<Uuid>` beside `jobs` (backwards compatible: existing media callers keep
  sending `jobs` and `requirements`). A deck output is the stored `document_id` returned by
  `produce.deck` (`as: "document"`), `decks.render` or `media.generate_deck`
  (`crates/actions/src/deck.rs`). The handler reads the stored document through the document
  store and `fetch_bytes`, supports the PPTX, POTX, PDF, PNG-ZIP and THMX output content types,
  and derives the slide/page count from the bytes (OOXML slide parts, `slide-N.png` entries, PDF
  page objects; THMX carries 0 slides). `deck_requirements` (`QcDeckRequirements`: `min_slides`,
  `max_slides`) yields
  `slides_below_min`, `slides_above_max` or `not_measured`; a missing document or missing bytes is
  `evidence_unavailable` and a non-deck document is `unsupported_evidence`. The judged evidence
  is returned in `QcOut.decks` as `QcDeckEvidenceOut` (`document_id`, `content_type`, `bytes`,
  `slides`, `sha256`) and the findings carry `document_id`.
- **Findings are returned against the evaluated evidence and judged by the pure module.**
  `crates/produce/tests/qc.rs` pins the pure verdict and findings. `crates/actions/tests/produce_phases.rs`
  exercises `produce.qc` over completed probe-job evidence and the asset phases.
  `crates/actions/tests/deck_output_quality.rs` exercises deferred deck-output QC over a stored
  PPTX and PDF. `crates/actions/tests/produce_procedures.rs` P6.2.2
  (`a_qc_fail_verdict_fails_the_run`) proves a QC fail verdict fails the run that invoked it;
  `seed/content-produce-procedures.json` carries the `produce.qc` stage rows
  (`merqi.produce.final_critique_gate`, `merqi.stages.audiobook.qa` and the `web_design_v2`
  verify stage), and `seed/content-stages.json` carries the folded `produce.qc` stage rows.
- **The recorded verdict/findings live on `run_step.output` for procedure runs.**
  `produce.qc` is an `effect: read` action; the procedure engine stores its returned `QcOut`
  (`verdict`, `findings`, `evidence`, `decks`) on the `run_step.output` JSONB row of the step
  that invoked it (pinned by `crates/actions/tests/produce_procedures.rs`
  `a_qc_fail_verdict_fails_the_run`, P6.2.2). A verdict `fail` fails the step and the run, so
  failed steps still carry the findings.
- **Direct invocations are persisted in `produce_qc_result` (GTM G3).** When `produce.qc` runs
  outside a procedure step (`ctx.usage.run_step_id` is absent), the handler writes one append-only
  tenant-scoped `produce_qc_result` row
  (`migrations/0289_produce_qc_result.sql`: `tenant_id`, optional `project_id`,
  `action = 'produce.qc'`, `request_id`, `actor_id`, `verdict`, `findings`, `evidence`, `decks`,
  `created_at`; RLS ENABLE + FORCE, tenant_isolation policy, tenant-composite FK to `project`,
  append-only trigger). The optional `project_id` input is validated tenant-scoped and anchors
  the result to a project; absent leaves it tenant-scoped only. The write goes through
  `crates/store/src/qc_read.rs::insert_direct_qc_result_tx`; read-back is
  `list_direct_qc_results_tx`, which returns `QcDirectResultRecord` rows with the same
  verdict/findings/evidence/decks shape as run-step findings, tenant-bound and optionally
  project-scoped.
- **Local read model `campaign.qc_findings_get` (WP-M5B-M4).** `crates/actions/src/campaign_performance.rs`
  registers `campaign.qc_findings_get` (read, `cards:read`, idempotent, closed input with only
  `campaign_id`, tenant-scoped). `crates/store/src/qc_read.rs` joins the campaign's project
  anchor (`campaign.project_id = run.project_id`) to `run_step` rows where
  `run_step.action = 'produce.qc'` and returns each row's `run_step.output` verdict, findings
  and evidence with its per-step source object (table `run_step`, column `output`, run and step
  ids). The response names its linkage basis explicitly, marks the source `unmeasured` with a
  reason when the campaign has no project anchor or a source has no rows. Direct `produce.qc`
  invocations outside a procedure run persist their verdict, findings, evidence and deck
  evidence in the append-only `produce_qc_result` table (migration 0289) and are returned in
  `direct_results` / `direct_result_count` / `direct_truncated` with the per-row source
  `produce_qc_result`; `status` is `measured` when a run step or a direct result exists.
  Foreign campaigns are refused 404 and every query binds `tenant_id`. No invented
  campaign-level linkage is claimed: the result is reachable through the campaign's project
  runs (`campaign.project_id = run.project_id`, direct results anchored by `project_id`) and
  the response says so.
- **Wave D D3 deck-output QC — locally built.** The Wave D D3 definition
  (`docs/plans/merqi/wave-d/campaigns.json`, `README.md`) wires step D3.2 `produce.qc` over the
  D3.1 `produce.deck` `DeckRenderOut.document_id` through `deck_documents`, with the
  `quality_check` recorded as built locally and live-pending.
- **Gap stated honestly.** The read model, store, migration, deck-output QC, tests
  (`@verify=CPERF.3`, `@verify=G3-DECK-QC`) and static harnesses exist as locally built source,
  merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25, live-pending; the live campaign-record reachability clause is live-pending
  and not claimed as live.

## Sources

- `docs/plans/merqi/M0/briefs/M5B-content-analysis.md`
- `docs/plans/merqi/M0/decisions/D7-content-capability-scope.md`
- `docs/plans/merqi/M2/architecture-design.md`
- `crates/actions/src/produce/qc.rs`
- `crates/produce/src/qc.rs`
- `crates/produce/tests/qc.rs`
- `crates/actions/src/deck.rs`
- `crates/actions/tests/deck_output_quality.rs`
- `crates/actions/tests/produce_phases.rs`
- `crates/actions/tests/produce_procedures.rs`
- `migrations/0289_produce_qc_result.sql`
- `seed/content-produce-procedures.json`
- `seed/content-stages.json`
- `docs/plans/merqi/M1/procedure-inventory.md`
- `crates/actions/src/campaign_performance.rs`
- `crates/store/src/qc_read.rs`
- `crates/actions/tests/campaign_performance.rs`
- `scripts/ci/tests/merqi_campaign_performance.sh`
- `docs/plans/merqi/wave-d/README.md`
- `docs/plans/merqi/wave-d/campaigns.json`

## Evidence status

The action, pure judge, seed rows, tests, deck-output QC input, `produce_qc_result` migration
and the local `campaign.qc_findings_get` / `qc_read` read model exist in the repository. Their
compile and runtime verdict is from PR #3449 CI (`b9b96f9849`), deployed 2026-12-25. No live QC execution
or campaign-record read-back was performed.

## Live clauses

| Clause | State |
|---|---|
| A live `produce.qc` run over a produced asset records its findings against that asset on a deployed build | live-pending |
| The QC result is reachable from the live campaign record through `campaign.qc_findings_get` on a deployed build | live-pending |
| A live `produce.qc` deck-output judgement over a stored deck document records its deck evidence and findings on a deployed build | live-pending |
| A live direct `produce.qc` invocation persists its verdict/findings in `produce_qc_result` and is read back tenant-scoped on a deployed build | live-pending |
| A required measure that was not measured is reported as a finding in the live record, never assumed a pass | live-pending |
