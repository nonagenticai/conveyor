---
document_id: "01a275b4-72a2-74f9-8af0-9d295f1fbd75"
version: 1
title: "Statement of Architecture Work — M2 the merqi consolidation increment's target architecture"
project: "M2"
unit: "M2"
category: "statement-of-architecture-work"
published_at: "2026-12-14T18:02:51.029710+00:00"
---

# Statement of Architecture Work — M2 the merqi consolidation increment's target architecture

The Phase A statement for project M2 (`01a260f9-567f-7bf9-a803-d62df315f434`), plan
`docs/plans/merqi/M0/briefs/M2-target-architecture.md`. The live record holds no standalone
`statement-of-architecture-work` document or row for M2; this statement is derived from the
brief, the stakeholder map and the live delivery contract, and its absence is recorded below.

## Assignment

- M2 is asked to deliver **one live architecture contract and its typed artefacts** for the
  whole merqi capability, so that the build can be held to a single design before any
  implementation unit is claimed (D6).
- The consumer is the programme: the SRO owns the implementation decision after validation; the
  Conveyor Architecture Board approves the contract and artefact conformance; M3, M4 and
  M5A–M5C are the delivery projects blocked until the contract and decision exist.
- The assignment excludes implementation, migrations, UI code, new walk rooms, new org units
  and any Twenty/growth runtime (brief §Boundary).

## Scope

- **Artefacts:** TOGAF ADM A–F artefacts (PSA/HLD/SD sets) through the modeller skills; the
  `architecture_contract`; the full capability design (flows, destinations, action families,
  aggregates/tables, procedures, tools, schemas, licence gates, per-programme budget); the
  client-surface reuse map; the input-only dependency confirmation; the fresh-agent validation
  evidence.
- **Phase set:** the record's artefacts span phase A/PSA (stakeholder map, drivers,
  requirements, solution concept), phase B/HLD (capability map, 183 entries) and phase C/HLD
  (client surfaces; content-run orchestration). The set document itself records A–B / PSA.
- **Boundary:** no runtime dependency on sales, marketing, growth or Twenty (D4); no new walk
  room or GEMBA amendment (D5); `produce.render` deferred to M5V #1749 under CR-M5T-004.

## Responsibilities

- **SRO** — reviews the M2 pack and decides; owns the D6 implementation decision and benefit
  realisation. No session writes that decision.
- **Conveyor Architecture Board (conveyor-approver seat)** — approves at a seat distinct from
  the author; certifies the delivery contract and typed artefacts against the tailored ADM
  profile.
- **programme-architect** — reviews the pack against the M0 blueprint delta and the artefact
  standard; raises deviations as decision records.
- **solution-architect** — authors the pack and the design.
- **Fresh independent verifier** — validates the completed design before the owner's decision;
  the builder never certifies its own subject.
- **M5T/M5V lanes** — own their delivery files; M2 reads M1 by reference and does not touch
  #1725 or #1749.

## Acceptance criteria

- M2.1 the contract is live and fits the blueprint; M2.2 the required artefacts are typed and
  valid and `check-modelling-skills` passes; M2.3 every capability screen names an existing
  `apps/web` or walk destination with no new walk room; M2.4 the input-only posture is confirmed
  for all four repositories; M2.5 the fresh-agent verdict is recorded before the owner's
  implementation decision.
- Each criterion has a `Verify:` command in the brief; an empty design-pack file fails.

## Contract

- The governing contract is the live delivery contract
  `01a26100-44bd-70f7-bd43-3d1701600ed8` (phase F, approved 2026-12-10T17:29:03Z by the
  conveyor-approver seat, approval `01a26100-5124-79b6-92ca-b57568c73da5`).
- **Determination — no standalone SoAW row or document is recorded for M2.** This statement is the
  assignment evidence; the delivery contract is the enforceable commitment. The project remains
  `paused` until the design pack, validation and owner decision are complete.

The gate recorded for this statement in its metadata is `01a26f94-b2fd-7392-afec-f2d38c896db0`.
