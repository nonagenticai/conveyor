---
document_id: "01a26617-4d8f-7382-9a48-1c8991c121d7"
version: 1
title: "Statement of Architecture Work — T14 Estate toolkits (retrospective, 2026-11-28)"
project: "T14"
unit: ""
category: "statement-of-architecture-work"
published_at: "2026-12-11T17:59:05.889468+00:00"
---

# Statement of Architecture Work — T14 Estate toolkits (retrospective, 2026-11-28)

## Assignment

The programme assigns T14 the retrospective reconstruction of the estate-toolkit import wave (SPEC_V2 §12) on T13's tool platform, under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14` and the tranche-4 authorisation. The assignment covers the record, not a rebuild: the live gate executed on 2026-11-26, the closure was recorded on 2026-11-27, and this document is the architecture of record for the delivered wave.

## Scope

IN: the `toolkit`, `tool`, `tool_binding` and `tool_call` rows for the estate services; the broker-only call path; the publication rule (probe and one live call); the `scientific_processor` scale discipline; the zero-use report; the outage unbind. OUT: rebuilding the broker or the tool family (T13), tool authoring and BYO (T15), the V1 external-action retirement beyond the provenance gate, any toolkit UI, and the scientific toolkit's own delivery (#560's draft).

## Responsibilities

The Architecture Board approves this Statement and the delivery contract; the programme architect (`conveyor-e2e`) owns the record and the Phase-G review; the conveyor-approver decides the gates under the delegation; the platform owner at T13 owns the broker, the effect classes and the credential profiles; the T14/T15 estate lane owns open item 1 (`scientific_processor`).

## Acceptance criteria

The SPEC_V2 §12 gate: each published toolkit has a probe and one live call; `scientific_processor` is scaled up for its probe and call and scaled back; a zero-use report exists; a backend outage unbinds new runs and in-flight runs finish. The instrument is `acceptance/programme/T14.toml`. At closure, three clauses pass and the scientific clause is open item 1, recorded not waived.

## Contract

The delivery contract for T14 is the live row this rework requests and the Board approves (kind `delivery_contract`, phase F); its Phase-G review is recorded against that contract at level `consistent`, citing this Statement and the closure review `01a21ca3`. This Statement itself is the Phase-A contract (kind `statement_of_architecture_work`); it is not the compliance subject — the delivery contract is.
