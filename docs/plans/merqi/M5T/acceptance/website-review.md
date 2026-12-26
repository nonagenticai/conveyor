---
document: merqi/M5T/acceptance/website-review
version: 1
status: draft
project: M5T
category: acceptance
owner: solution-architect
reviewer: programme-architect
review_date: 2027-01-15
---

# M5T acceptance — website review produces documents and changes nothing live (M5T.7)

Status: acceptance verify record authored from existing repository evidence. No live website was
reviewed, modified or deployed by this record; every live clause is marked live-pending.

## Scenario (M5T.7)

From `docs/plans/merqi/M0/briefs/M5T-content-tool-estate.md`:

> **M5T.7 — website review produces documents and changes nothing live.** Given a website review
> procedure in the v1 scope, when it runs, then the review report and the redesign
> specification/mockup are conveyor documents on the work, and no live website is modified,
> deployed or redesigned.

## Design grounded in the repository

- **The website review blueprint is resolved data.** `crates/produce/blueprints/website_review.json`
  carries the review procedure (`capture` → `analyse.site`, `analyse`/`slide_plan` →
  `analyse.assess`, `slides` → `decks.render`, `report` → `analyse.report`, `store` →
  `documents.compose`, with opt-in `critique`/`critique_store`, `redesign` → `produce.redesign`,
  `redesign_store` → `documents.compose`, `script`, `narrate`, `record`, `compile`,
  `growth_bundle` and `deliver` → `produce.deliver`). The redesign blueprints
  `crates/produce/blueprints/web_design.json` and
  `crates/produce/blueprints/web_design_v2.json`, and the audit blueprints
  `crates/produce/blueprints/cro_audit.json` and `crates/produce/blueprints/seo_audit.json`,
  carry the same resolved phases with empty `unresolved` lists.
- **The deliverables are conveyor documents on the work.** `crates/actions/tests/analysis_scan_run.rs`
  (ANA.P3.1) compiles the committed `website_review` blueprint through `produce.run` into a
  workflow, runs its nodes and asserts the findings land on a stored document's metadata.
  `crates/actions/tests/audit_family.rs` (AUD.P5.1, AUD.P7.1) asserts the opt-ins store their
  documents and every audit blueprint resolves and stores its report. `produce.redesign`
  (`crates/actions/src/produce/redesign.rs`) returns a typed redesign and `crates/actions/tests/analyse_actions.rs`
  pins it; `webdesign.redesign`/`webdesign.refine` (`crates/actions/src/produce/webdesign.rs`,
  `crates/actions/tests/webdesign.rs`) store a new self-contained HTML document; `produce.deliver`
  (`crates/actions/src/produce/deliver.rs`) stores the delivery manifest as an `export`
  document. The document revision model is `crates/store/src/document.rs`.
- **Read-only boundary — no live website change.** The procedure's phases contain no deploy,
  publish-site or cutover action; the outputs are documents only. `D7`
  (`docs/plans/merqi/M0/decisions/D7-content-capability-scope.md`) fixes that website work
  delivers a review report plus a redesign specification/mockup as documents and does not modify,
  deploy or redesign a live website. The M5C brief records the amended boundary that website
  content publication is a separate owner decision under the W1 scope, not this acceptance.
  Therefore **no live website is modified, deployed or redesigned** by a website review
  procedure.

## Sources

- `docs/plans/merqi/M0/briefs/M5T-content-tool-estate.md`
- `docs/plans/merqi/M0/briefs/M5C-website-review-redesign.md`
- `docs/plans/merqi/M0/decisions/D7-content-capability-scope.md`
- `docs/plans/merqi/M5T/tool-estate-spec.md`
- `docs/SPEC_V2.md`
- `crates/produce/blueprints/website_review.json`
- `crates/produce/blueprints/web_design.json`
- `crates/produce/blueprints/web_design_v2.json`
- `crates/produce/blueprints/cro_audit.json`
- `crates/produce/blueprints/seo_audit.json`
- `crates/actions/src/produce/redesign.rs`
- `crates/actions/src/produce/webdesign.rs`
- `crates/actions/src/produce/deliver.rs`
- `crates/store/src/document.rs`
- `crates/actions/tests/analysis_scan_run.rs`
- `crates/actions/tests/audit_family.rs`
- `crates/actions/tests/analyse_actions.rs`
- `crates/actions/tests/webdesign.rs`
- `crates/actions/tests/produce_blueprints.rs`

## Evidence status

The blueprints, actions, document store and tests exist in the repository. Their compile and runtime verdict is from PR #3449 CI (`b9b96f9849`), deployed 2026-12-25. No live website was reviewed or
changed and no live document was composed for this record.

## Live clauses

| Clause | State |
|---|---|
| A live website review procedure run stores the review report document on the work | live-pending |
| A live redesign run stores the redesign specification/mockup as a conveyor document on the work | live-pending |
| A live run confirms no live website is modified, deployed or redesigned | live-pending |
