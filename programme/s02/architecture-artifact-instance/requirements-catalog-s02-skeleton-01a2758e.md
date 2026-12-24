---
document_id: "01a2758e-e39c-7481-8d14-547f12bc63f6"
version: 1
title: "Requirements catalog — S02 Skeleton"
project: "S02"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:41:10.276040+00:00"
---

# Requirements catalog — S02 Skeleton

## Metadata

Retrospective catalog for S02, authored 2026-11-26. Phase a, plateau psa, kind catalog; owner the programme architect under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; reviewer the Architecture Board; subject project 01a1d039-0d27-7b45-abb5-bf851a4c3d4a. Each requirement names the gate that can fail it.

## Entries

Ten requirements cover the skeleton. The first two make tenancy structural: eleven tables and forced row-level security, including the owner role. The next two make identity and entitlement fail closed: OIDC with a dev path that production refuses, and a licence row whose absence is a typed refusal. The job requirements are the core of issue #2: claim with a fenced lease, kill and reclaim, and the two-worker proof that a long handler runs exactly once. The last three make the surface observable and honest: SSE replay by Last-Event-ID, an append-only audit, and a served contract that matches its committed lock.

## Links

The catalog derives from the driver/goal/objective catalog: every requirement is traceable to one of the six drivers. The solution concept realizes this catalog, and the data entity catalog names the tables the first requirement fixes. The acceptance manifest acceptance/programme/S02.toml is the executable form of these ten gates, so the requirement set and the verifier cannot drift silently.

## Document

The document records the requirements as the plan's §5 deliverables and §7 gate state them, dated to the retrospective. It adds no requirement the plan does not already carry, and it removes none: the two-worker proof is issue #2's P2 and is listed explicitly rather than folded into the generic kill gate. That separation matters, because the kill proof and the long-handler proof fail for different reasons.
