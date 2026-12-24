---
document_id: "01a27597-a842-73ff-b427-ed0e8dde8d48"
version: 1
title: "Requirements Catalog — S12 UI Build-out (Phase A)"
project: "S12"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:41:48.417363+00:00"
---

# Architecture artefact

## Metadata

Type: catalog. Title: Requirements Catalog — S12 UI Build-out (Phase A). Version 1. Owner: the conveyor programme session. Reviewer: the Architecture Board's published standing delegation. Review date 2026-11-28. Phase A of the delivery ADM, plateau delivery. The related project is S12, the UI build-out; the record row is closed and this artefact set is the retrospective document the close gate reads. The requirements the UI build-out is accepted against.

## Entries

R1, R3, R4, R5 and R6–R8 are delivered and their instruments are named: the 22 screen specs, the api client, the parity check, the real-binary harness and the OIDC helper. R2 is the gate sentence and is met at `9ef678e0f`: the `ea03b188a` audit's three happy-path-only specs, six specs missing an empty state, two missing a rendered refusal and the unspecced eval-run screen were repaired by #965 (PR #973), whose `eval-run.spec.ts` is screen 16's dedicated spec.

## Links

Each requirement realizes the solution concept: R1's rows become screens, R3–R5 are the client, the coverage check and the harness, and R6–R8 are the decision and eval views. R2's instrument is the spec set #965 completed at `9ef678e0f`, and no other requirement depends on it.

## Document

The catalog is the acceptance set the closure review reads. Its Results and Status sections record the delivered state honestly: four requirements delivered before the gate's repair, and the gate met at `9ef678e0f` once #965 landed.
