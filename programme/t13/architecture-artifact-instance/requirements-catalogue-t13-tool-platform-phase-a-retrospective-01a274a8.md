---
document_id: "01a274a8-a815-73de-b475-cec39ddc8bc3"
version: 1
title: "Requirements Catalogue — T13 Tool platform (Phase A, retrospective)"
project: "T13"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T13:12:41.114777+00:00"
---

# Requirements catalog — T13 tool platform

## Metadata

Retrospective catalog for T13, authored 2026-11-26 from SPEC_V2 §11.1–§11.10, the T13 row in SPEC_V2 §12 and the project transcript. Phase a, plateau psa, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d37-730f-8f8a-2f50e5a0933d.

## Entries

Ten requirements. R1 to R6 restate the six SPEC_V2 §12 gate clauses and name their proofs: broker dispatch, the ledger row, the destructive refusal, the closed-schema refusal, the tenant-prefixed round trip and prompt secrecy. R7 and R8 make the binding row the authority and keep credential resolution behind an alias. R9 makes retries safe. R10 is the instrument requirement that gives every refusal its force: the counting stub proves the call did not leave the process.

## Links

This artefact carries one typed edge: Driver/goal/objective — T13 tool platform as derivation, because each requirement serves a stated goal. Every edge names another artefact this pack creates, so the set has no orphan.

## Document

Purpose: state the requirements the tool platform must satisfy. Scope: broker dispatch, ledger, effect gating, schema refusal, credentials, storage, idempotency and instrumentation. It was reconstructed retrospectively on 2026-11-26 from the verified tests and the manifest, so each acceptance line names a check that actually ran at lane head 582e2dc6 rather than a check the pack hopes will run.
