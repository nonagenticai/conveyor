---
document: merqi/M5C/acceptance/redesign-spec
version: 1
status: draft
project: M5C
category: acceptance
owner: solution-architect
reviewer: programme-architect
review_date: 2027-01-15
---

# M5C acceptance — a redesign specification is produced as a document (M5C.2)

Status: acceptance verify record authored from existing repository evidence. No live redesign or
deployment is claimed; every live clause is marked live-pending.

## Scenario (M5C.2)

From `docs/plans/merqi/M0/briefs/M5C-website-review-redesign.md`:

> **M5C.2 — a redesign specification is produced as a document.** Given a reviewed website, when
> the redesign procedure runs, then the redesign specification/mockup is stored and versioned as
> a conveyor document, and no live website is modified, deployed or cut over.

## Design grounded in the repository

- **The redesign action writes a document, not a deployment.** `crates/actions/src/produce/redesign.rs`
  registers `produce.redesign`: it loads the captured site document hash-verified through the
  document byte fetch, asks the shared compose/inference transport for a typed answer, validates
  the answer locally and returns the redesign (title, summary, ordered changes); an unusable
  answer is a typed `422 redesign-invalid`. The pure shape lives in
  `crates/produce/src/redesign.rs`. `crates/actions/tests/analyse_actions.rs` proves
  `produce.redesign` executes against the declared inference service through the shared compose
  transport and binds its answer to the local floor.
- **The mockup/document path is the existing self-contained HTML document action.**
  `crates/actions/src/produce/webdesign.rs` registers `webdesign.redesign` and
  `webdesign.refine`, turning a stored page into a new stored, self-contained HTML document; the
  pure logic is `crates/produce/src/webdesign.rs`. `crates/actions/tests/webdesign.rs` (WD.1
  `redesign_stores_html`, WD.2 `redesign_refuses_unusable`, WD.3 `refine_new_document`, WD.4
  `rejects_unknown_members`) pins that the result is a new document and an unusable answer is
  `422`.
- **The website blueprints order these into a document deliverable.**
  `crates/produce/blueprints/web_design.json` and
  `crates/produce/blueprints/web_design_v2.json` run `capture` (`analyse.site`), `redesign`
  (`produce.redesign`), `screenshot` (`media.render_html`), `animate` (`decks.animate`) and
  `deliver` (`produce.deliver`); `crates/produce/blueprints/website_review.json` adds the
  `redesign` and `redesign_store` (`documents.compose`) phases and the `deliver`
  (`produce.deliver`) phase. `crates/actions/tests/audit_family.rs` drives these opt-ins and
  asserts the stored documents; `crates/actions/tests/produce_phases.rs` and
  `crates/actions/src/produce/deliver.rs` pin `produce.deliver`'s manifest as an `export`
  document with its first revision, and `crates/actions/tests/audit_media_deliver.rs` pins the
  materialised media artefact.
- **Versioning is the existing document revision model.** The documents and revisions live in
  `crates/store/src/document.rs`; the deliverable is a document revision, never a live site
  change. No blueprint phase in the website family calls a deploy, publish-site or cutover
  action; `D7` fixes the document-only boundary, and the M5C brief records the amended boundary
  that website content publication belongs to the separate W1 scope, not M5C.

## Sources

- `docs/plans/merqi/M0/briefs/M5C-website-review-redesign.md`
- `docs/plans/merqi/M0/decisions/D7-content-capability-scope.md`
- `docs/plans/merqi/M2/architecture-design.md`
- `crates/actions/src/produce/redesign.rs`
- `crates/produce/src/redesign.rs`
- `crates/actions/src/produce/webdesign.rs`
- `crates/produce/src/webdesign.rs`
- `crates/actions/src/produce/deliver.rs`
- `crates/store/src/document.rs`
- `crates/produce/blueprints/website_review.json`
- `crates/produce/blueprints/web_design.json`
- `crates/produce/blueprints/web_design_v2.json`
- `crates/actions/tests/analyse_actions.rs`
- `crates/actions/tests/webdesign.rs`
- `crates/actions/tests/audit_family.rs`
- `crates/actions/tests/produce_phases.rs`
- `crates/actions/tests/audit_media_deliver.rs`
- `docs/plans/merqi/M5T/acceptance/website-review.md`

## Evidence status

The redesign actions, blueprints, document store and tests exist in the repository. Their compile and runtime verdict is from PR #3449 CI (`b9b96f9849`), deployed 2026-12-25. No live document was
composed and no live website was touched for this record.

## Live clauses

| Clause | State |
|---|---|
| A live redesign procedure run stores and versions the redesign specification/mockup as a conveyor document on the tenant work | live-pending |
| No live website is modified, deployed or cut over by the redesign run | live-pending |
| The versioned document is readable back on the deployed build | live-pending |
