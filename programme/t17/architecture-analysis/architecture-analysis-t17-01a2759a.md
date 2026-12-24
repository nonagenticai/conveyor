---
document_id: "01a2759a-355e-7254-a6ac-e72a1bdafcfa"
version: 1
title: "Architecture Analysis — T17"
project: "T17"
unit: "T17"
category: "architecture-analysis"
published_at: "2026-12-14T17:45:27.949964+00:00"
---

# Architecture Analysis — T17

## Current state

Section 12 defines T17 as tenant asset authoring: chat and document intake producing drafts of every tenant asset — organisation, jobs, procedures, packs, policies, templates and tool requests — with the review queue and publication. The slice generalises §5.7's authoring path, which reuses the intake pipeline that converts an SOP, so the same path drafts every tenant-scoped asset the tenant needs. The gate is that a tenant supplies a short brief plus documents and a reviewed catalogue of departments, jobs, procedures and policies is published, and that no asset can publish itself or widen a tool grant. The first-wave asset matrix, the review depth per asset type and the first wave itself ship with this slice.

## Options considered

Every output is a draft behind a review gate (tenant-configurable, default human), never a direct publication, and publication is a release and a gate. Asset creation is dependency-ordered — industry → department → job/capability → procedure → knowledge pack → policies/templates → tools — and the authoring job refuses a draft whose referenced asset is unpublished. The authoring job family is ordinary jobs on the two executors, with the pipeline expressed as a procedure rather than a hard-coded wizard, and chat input is a request rather than a decision: rules/laya route it, the LLM drafts, and a person approves. The chat surface and documents can never grant a tool, widen an effect ceiling, approve their own artefact or change an approval policy.

## Risks

Authoring injection and knowledge poisoning are the named risk: an SOP, document, diagram or chat message can carry instructions or false doctrine into a procedure or any tenant asset (R17). The mitigations are that every source is untrusted input, every derived artefact is a draft behind a human gate, provenance is recorded, and no source can grant a tool, widen an effect ceiling or change a policy. The gate's two refusals are the first checks — an asset that tries to publish itself and an asset that tries to widen a tool grant. A draft whose dependency is unpublished must refuse rather than publish a dangling reference, and the review queue must record the reviewer and the evidence.

## Dependency map

T17 is ordered after T16 and T3: T16 proves SOP/ontology ingestion on the tool spine and T17 generalises it, while T3 supplies the PM job and project lifecycle the authoring project runs under. T18's live acceptance waits on T17, and T19F depends on T17's authoring route (`kind='policy'` publication), which is already built. T17's tool-request output sits beside T15's tool-authoring paths (D43), both behind the same review gate. The direction is T16/T3 → T17 → T18/T19F, with T17 as the general intake layer every later asset kind reuses.

Sources: docs/SPEC_V2.md (§5.7, §12, §14, §15.1)
