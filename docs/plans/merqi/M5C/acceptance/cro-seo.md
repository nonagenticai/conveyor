---
document: merqi/M5C/acceptance/cro-seo
version: 1
status: draft
project: M5C
category: acceptance
owner: solution-architect
reviewer: programme-architect
review_date: 2027-01-15
---

# M5C acceptance — CRO and SEO analyses carry their evidence (M5C.3)

Status: acceptance verify record authored from existing repository evidence. No live CRO/SEO
audit is claimed; every live clause is marked live-pending.

## Scenario (M5C.3)

From `docs/plans/merqi/M0/briefs/M5C-website-review-redesign.md`:

> **M5C.3 — the CRO and SEO analyses carry their evidence.** Given the review findings, when the
> CRO and SEO procedures run, then each recommendation names the evidence it rests on, and an
> unmeasured claim is marked unmeasured.

## Design grounded in the repository

- **The CRO and SEO blueprints are data with resolved phases.**
  `crates/produce/blueprints/cro_audit.json` and `crates/produce/blueprints/seo_audit.json`
  carry the `cro_audit` and `seo_audit` blueprints (`family: analysis`): `crawl` (`analyse.site`),
  `analyse` (`analyse.assess`), `script` (`produce.script`), `slides` (`decks.render`), `narrate`
  (`produce.speech`), `record` (`media.record_browser`), `compile` (`media.compile_video`),
  `report` (`analyse.report`), `store` (`documents.compose`) and `deliver` (`produce.deliver`);
  optional phases carry `when` gates. Both have empty `unresolved` lists.
- **The audit family execution is pinned by tests.** `crates/actions/tests/audit_family.rs`
  covers AUD.P1.1 (`seo_audit_runs_the_narrated_chain_and_stores_the_deliverable`), AUD.P2.1/P2.2
  (`cro_audit_ai_intent_and_video_toggle`), AUD.P1.6 (`toggle_off_variants_are_scan_only`) and
  AUD.P7.1 (`every_audit_blueprint_resolves_and_stores_its_report`), driving the committed
  blueprints through `produce.run` and the real workflow node executor and asserting the stored
  report documents.
- **Evidence and unmeasured marking are explicit in the analysis actions.**
  `crates/actions/tests/audit_variants.rs` pins that the intent reaches the report and every
  finding, that `include_llm` off makes no model call while on makes the call and degrades to a
  successful report when the model fails, and that sealed auth never leaks its plaintext into
  the response, findings or report. `crates/actions/src/analysis/critique.rs` registers
  `analyse.compare`, `analyse.report_pdf` and `analyse.fixes_rank`;
  `crates/actions/tests/analyse_actions.rs` ANA.P3.2
  (`fixes_rank_marks_unmeasured_and_empty`) pins that a recommendation without a cost or source
  is marked unmeasured rather than filled with an invented figure. `crates/actions/src/analysis/assess.rs`
  and `crates/actions/src/analysis/report.rs` hold the rubric assessment and the report
  assembly; `crates/actions/tests/audit_report_artefacts.rs` pins the report artefacts.
- **Boundary:** the CRO/SEO recommendations and evidence are stored as conveyor documents; no
  live website is modified, deployed or cut over and no external publishing occurs (`D7`).

## Sources

- `docs/plans/merqi/M0/briefs/M5C-website-review-redesign.md`
- `docs/plans/merqi/M0/decisions/D7-content-capability-scope.md`
- `docs/plans/merqi/M2/architecture-design.md`
- `crates/produce/blueprints/cro_audit.json`
- `crates/produce/blueprints/seo_audit.json`
- `crates/actions/tests/audit_family.rs`
- `crates/actions/tests/audit_variants.rs`
- `crates/actions/tests/analyse_actions.rs`
- `crates/actions/tests/audit_report_artefacts.rs`
- `crates/actions/src/analysis/critique.rs`
- `crates/actions/src/analysis/assess.rs`
- `crates/actions/src/analysis/report.rs`
- `crates/actions/src/analysis/actions.rs`
- `seed/content-stages.json`
- `docs/plans/merqi/M1/procedure-inventory.md`

## Evidence status

The blueprints, actions and tests exist in the repository. Their compile and runtime verdict is from PR #3449 CI (`b9b96f9849`), deployed 2026-12-25. No live CRO or SEO audit was executed for this
record.

## Live clauses

| Clause | State |
|---|---|
| A live CRO/SEO procedure run names the evidence each recommendation rests on | live-pending |
| An unmeasured claim is marked unmeasured in the live CRO/SEO document, never invented | live-pending |
| The stored CRO/SEO report document is readable back on the deployed build | live-pending |
