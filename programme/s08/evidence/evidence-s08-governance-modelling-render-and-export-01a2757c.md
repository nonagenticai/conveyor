---
document_id: "01a2757c-5496-74a4-a7e7-2fd66466a717"
version: 1
title: "Evidence — S08 Governance, modelling, render and export"
project: "S08"
unit: "S08"
category: "evidence"
published_at: "2026-12-14T17:02:40.819341+00:00"
---

# Evidence — S08 Governance, Modelling and Render (retrospective, 2026-11-27)

## Claim

S08 is built and its acceptance is proven by `acceptance/programme/S08.toml`: the Part A round-trip, the TOC cycle refusal, the absence of a duplicate principles/decisions surface, three golden models in SVG/PNG/PDF, the profile's write-time 422, the XMI round-trip, the post-commit validation job, deterministic ids, the two retention producers and the render byte-route parity.

## Evidence

The evidence is the slice plan's §7.2 completion record (2026-11-08), the migrations 0008–0010, the seven S08 tables, the 68 actions in the registry, the checked-in golden bytes and manifest, the XMI round-trip fixtures, the retention tests and the two byte routes. The record row at the 2026-11-27 snapshot is closed at version 8 with meta.measured_status built; the lifecycle set is supplied by this rework.

## Verification

Verification is `verify-project.py --project S08` at a fresh snapshot: 17 checks plus the gate, 0 failures. The gate binaries are the plan's §7 commands; the manual Archi 5.10 check is not part of the automated receipt and is carried as an open item. The closure gate is a separate decision by an approver distinct from its requester.

## Links

The links are the slice plan, the acceptance manifest, the seven A–D artefacts and the architecture-artefact index, the delivery contract, the Phase-G review and the closure review. The plan is `docs/plans/slices/S08-governance-modelling.md`; the manifest is `acceptance/programme/S08.toml`; the artefacts are the seven titles in the index.

## Gap

The gap is the manual Archi 5.10 XMI round-trip: the automated xmi_roundtrip test proves the canonical multiset and the unsupported[] reporting for the fixtures, but no third-party Archi import is recorded. The second gap is the empty-RM derivation: the profiles were derived from the registry, fr's render map and the standard because RM's modelling tables held zero rows; if they become populated, the extract must be re-run. Neither gap is a non-conformance; both are named risks S08-R1 and S08-R2.
