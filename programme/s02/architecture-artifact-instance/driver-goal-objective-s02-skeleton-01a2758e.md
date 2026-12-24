---
document_id: "01a2758e-dd36-74d7-9b55-8da0060364f3"
version: 1
title: "Driver/goal/objective — S02 Skeleton"
project: "S02"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:41:06.781866+00:00"
---

# Driver/goal/objective — S02 Skeleton

## Metadata

Retrospective catalog for S02, authored 2026-11-26 from the slice plan and the delivered workspace. Phase a, plateau psa, kind catalog; owner the programme architect under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; reviewer the Architecture Board; subject project 01a1d039-0d27-7b45-abb5-bf851a4c3d4a.

## Entries

Six drivers anchor the skeleton. Two tenants must share one product without a fork, so isolation is forced in the database rather than remembered in the application. Long agent work must survive a worker death, so the job lease is renewed and reclaimed rather than trusted. The UI must replay what happened, so the event stream is ordered and resumable. A licence must fail closed, and the audit must stay append-only, because both are decision evidence. The sixth driver is the programme's: the boundary must be stable enough that S03, S04 and S06 build on it instead of reopening it.

## Links

The catalog derives from the stakeholder map, because each driver exists to serve a named actor. The requirements catalog derives from this catalog in turn, so the chain stakeholder → driver → requirement → solution is unbroken. The objectives are phrased as testable outcomes, which is why the requirements that follow can each name a gate rather than an intention.

## Document

The document records the drivers as the plan's §1 objective and §3 scope state them, dated to the retrospective. It does not invent a new driver: the six are the plan's own reasons for the eleven tables, the five crates and the two apps. The objectives are the ones the §7 gate can fail, which is the property that makes this catalog useful rather than decorative.
