---
document: merqi/M5B/acceptance/research
version: 1
status: draft
project: M5B
category: acceptance
owner: solution-architect
reviewer: programme-architect
review_date: 2027-01-15
---

# M5B acceptance — audience and market research uses the existing actions (M5B.4)

Status: acceptance verify record authored from existing repository evidence. No live research run
or external fetch is claimed; every live clause is marked live-pending.

## Scenario (M5B.4)

From `docs/plans/merqi/M0/briefs/M5B-content-analysis.md`:

> **M5B.4 — audience and market research uses the existing actions.** Given a research question,
> when the research procedure runs, then `webscraper.*` and `analyse.*` supply the evidence, and
> the result is stored as a document with its sources.

## Design grounded in the repository

- **The research evidence actions are registered.** `crates/actions/src/integrations/research_evidence.rs`
  registers the eight `research.*` actions: `research.repo_snapshot`, `research.repo_read`,
  `research.book_query`, `research.media_search`, `research.media_transcript`,
  `research.papers_search`, `research.web_capture` and `research.artifact_lookup`.
  `crates/actions/src/integrations/research.rs` registers `webscraper.scrape_url` and
  `webscraper.scrape_bulk`; `crates/actions/src/analysis/` holds `analyse.site`, `analyse.content`,
  `analyse.brand`, `analyse.brand_extract`, `analyse.icp`, `analyse.assess`, `analyse.report` and
  the related reads (registered in `crates/actions/src/analysis/actions.rs`,
  `crates/actions/src/analysis/assess.rs`, `crates/actions/src/analysis/report.rs`,
  `crates/actions/src/analysis/content.rs`, `crates/actions/src/analysis/brand.rs`,
  `crates/actions/src/analysis/brand_extract.rs`, `crates/actions/src/analysis/icp.rs`).
- **The evidence contracts and typed absences are pinned by tests.**
  `crates/actions/tests/research_evidence.rs` drives the eight evidence actions against a local
  stub and asserts typed absence/refusal paths: repo snapshot pins commit and blob SHAs (B03.1),
  repo read pins the blob SHA and refuses a branch, traversal and outside paths (B03.2, BLR.10,
  BLR.11, BLR.12), and an unconfigured provider or 404/401 is a typed answer, never an empty
  success. `crates/actions/tests/research_tools.rs` pins the declared calls reaching the named
  operation. `crates/actions/tests/analyse_actions.rs` pins the site/analyse family reading
  stored evidence, and `crates/actions/tests/analysis_scan_run.rs` proves the analysis scan
  stores its findings document on tenant evidence.
- **The result document path exists.** The analysis blueprints `growth_bundle` and
  `marketing_scorecard` compose their report and store it with `documents.compose`
  (`crates/produce/blueprints/growth_bundle.json`,
  `crates/produce/blueprints/marketing_scorecard.json`); `crates/actions/tests/audit_family.rs`
  runs those blueprints and asserts the stored findings documents, and
  `crates/actions/tests/audit_report_artefacts.rs` pins the report artefacts (scorecard PDF,
  growth-bundle traceable snippets). Research findings therefore land as conveyor documents with
  their source citations on the existing document store, not a second analytics store.
- **Boundary:** the research output is a conveyor document; external publishing is out of v1
  (`D7`), and no second analytics/event store or client-side dashboard is introduced.

## Sources

- `docs/plans/merqi/M0/briefs/M5B-content-analysis.md`
- `docs/plans/merqi/M0/decisions/D7-content-capability-scope.md`
- `docs/plans/merqi/M2/architecture-design.md`
- `docs/plans/merqi/V2-ROADMAP.md`
- `crates/actions/src/integrations/research_evidence.rs`
- `crates/actions/src/integrations/research.rs`
- `crates/actions/src/analysis/actions.rs`
- `crates/actions/src/analysis/assess.rs`
- `crates/actions/src/analysis/report.rs`
- `crates/actions/src/analysis/content.rs`
- `crates/actions/src/analysis/brand.rs`
- `crates/actions/src/analysis/brand_extract.rs`
- `crates/actions/src/analysis/icp.rs`
- `crates/actions/tests/research_evidence.rs`
- `crates/actions/tests/research_tools.rs`
- `crates/actions/tests/analyse_actions.rs`
- `crates/actions/tests/analysis_scan_run.rs`
- `crates/actions/tests/audit_family.rs`
- `crates/actions/tests/audit_report_artefacts.rs`
- `crates/produce/blueprints/growth_bundle.json`
- `crates/produce/blueprints/marketing_scorecard.json`

## Evidence status

The research and analysis actions, blueprints and tests exist in the repository. Their compile and runtime verdict is from PR #3449 CI (`b9b96f9849`), deployed 2026-12-25. No live external source was
fetched and no live research document was stored for this record.

## Live clauses

| Clause | State |
|---|---|
| A live research procedure run supplies evidence from `webscraper.*` and `analyse.*` against the tenant's destinations | live-pending |
| The result is stored as a live conveyor document with its source citations | live-pending |
| An unavailable source is recorded as a typed absence in the live document, never an empty success | live-pending |
