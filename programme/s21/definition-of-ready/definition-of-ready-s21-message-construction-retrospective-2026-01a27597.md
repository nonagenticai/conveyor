---
document_id: "01a27597-4e88-77eb-8f75-faa63fec8d7a"
version: 1
title: "Definition of ready — S21 Message construction (retrospective, 2026-11-28)"
project: "S21"
unit: ""
category: "definition-of-ready"
published_at: "2026-12-14T17:41:22.293870+00:00"
---

# Definition of ready — S21 Message construction (retrospective, Phase G)

## Independent

The pack writes only S21's record rows against the pinned 2026-11-28 snapshot; its product is in the tree and its units are the pack, its receipt and the close-gate documents, not a rebuild. No other member's act depends on this pack, and the pack depends on no member's act: the other tranche-9 packs share the snapshot and the cadence, but not a row S21 writes. Independence is therefore about the record, not about the programme calendar.

## Negotiable

The pack supplies the lifecycle set the standard binds — charter, baseline, contract, review, the Phase A–D artefacts and the close-gate document set of eight authored documents plus the artefact index — while the tranche review and production promotion belong to other roles. What is not negotiable is the honesty of the record: the live proof is recorded blocked, the tranche authorisation is escalated rather than assumed, and no green product gate is claimed. The scope of the pack can be refined; its evidence standard cannot.

## Valuable

The benefit is B1: every model call is explicable without storing the prompt text, because the recipe pin, the source identities and the SHA-256 make a past call reproducible and the audit names `(prompt_ref, prompt_sha256)`. A reviewer can move from a finding to the call and to the text it was found against, and the prompt is not a second data store to secure. The pack is what lets the tranche review read that benefit from a record rather than from a claim.

## Estimable

At the readiness snapshot the project carries five open packages — one P0 and four P1 — and the WSJF inputs recorded by the tranche-9 PI plan are business value 9, time criticality 6, risk reduction 7 and job size 8. The factory journals every act, so an interrupted run resumes at the member it stopped on, and each package maps to a row this pack or its receipt supplies or explicitly escalates. The estimate is the package count, not a guess at effort.

## Small

One pack, one factory run, one receipt and one close-gate document set; no product rebuild, no migration, no cluster change and no service deploy. The unit is one branch and one pull request on the issue lane, and the pack's own content is the deliverable. Anything larger — a second prompt surface, a live wire run, a tranche authorisation — is out of this unit by construction.

## Testable

Every claim has an executable check: the offline content checker at the pinned snapshot, the factory's post-write receipt with one row per manifest check, the close-gate document set the standard requires, and the tranche exit gate that refuses a stale or red receipt. The audit half of the gate is the one claim whose evidence is stated rather than assumed: the review evidence records that no audit suite in the tree at 2026-11-28 asserts the `(prompt_ref, prompt_sha256)` pair, instead of naming one.

## Dependencies

The plan declares S09, S11, S13, S15, S16, T2 and T13 as upstream: retrieval and strata packs, procedure and step rows, the `agent.run` surface, the capability and knowledge tables, the prompt audit, and the release and executor contract. The project row records the same edges, and every S21 linked issue is closed at the snapshot. The executor budget mechanism is out of every S21 step and arrives from another lane; the live proof depends on the owner's licensed caller, which is a provisioning act, not a build.

## Notes

- This document records no project-specific readiness rule beyond the six INVEST tests in `docs/plans/03-DELIVERY.md`.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
