---
document_id: "01a2759d-323d-72aa-ae1f-9bf5a4efcb60"
version: 1
title: "Definition of Ready — M2 the merqi consolidation increment's target architecture"
project: "M2"
unit: "M2"
category: "definition-of-ready"
published_at: "2026-12-14T17:48:41.977984+00:00"
---

# Definition of Ready — M2 the merqi consolidation increment's target architecture

The INVEST test every M2 unit must pass before it is claimed. Source: the M2 brief's Definition
of Ready (`docs/plans/merqi/M0/briefs/M2-target-architecture.md`), with the live project row
`01a260f9-567f-7bf9-a803-d62df315f434` (`paused`, version 5).

## Independent

The design's artefacts are this project's own files. M2 reads M1's published inventory by
reference and lands no build code; it must not touch the M5T or M5V lane files (#1725, #1749).
The live record supports this: M2 owns its eleven artefact rows and its own documents, and the
contract's design pack is `docs/plans/merqi/M2/`.

## Negotiable

The outcome is fixed: one live architecture contract and typed artefacts the build is held to.
The artefact family, model keys and section placement are settled at delivery, not in the
brief. The brief states this explicitly; the design pack files are absent, so the placement
remains open.

## Valuable

The design is the gate every implementation unit is held to (D6) and the evidence on which the
owner's implementation decision rests. Without M2, M3, M4 and M5A–M5C have no live contract and
no start authority.

## Estimable

The estimate is baselined on M1's published inventory: `capability-inventory.md`,
`disposition-register.md`, `procedure-inventory.md`, `duplication-map.md` and
`benefit-baselines.md`. The five artefact families and their gates are named in the acceptance
scenarios M2.1–M2.5.

## Small

One brief, one design unit, one PR; no implementation, migration or UI code. The project row
shows two cards and one board, and the expected outputs are the sixteen declared project
documents, of which the design pack and validation remain outstanding.

## Testable

Every scenario carries a `@verify` id (M2.1–M2.5), and every artefact `Verify:` line asserts
named content, so an empty file fails. Current testability is limited by the absent design-pack
files and the unrun `check-modelling-skills` command.

## Dependencies

| Relation | Target | Evidence |
|---|---|---|
| needs | M0 | project `meta.depends_on`: `{kind: needs, to: M0}`; the definition set |
| needs (brief) | M1 | the measured current state and signed drops |
| blocks | M3, M4, M5A, M5B, M5C | no delivery starts without the live contract and owner decision |
| related | M6 | only if M1 confirms an autonomy-governance gap the design cannot close |
| must not touch | #1725, #1749 | M5T lane file and M5V studio lane |
| tranche | Tranche 14 (`planned`) | exit requires M1 and M2 to publish their inception outputs |
