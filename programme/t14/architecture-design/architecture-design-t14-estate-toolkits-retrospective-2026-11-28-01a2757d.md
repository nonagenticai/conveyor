---
document_id: "01a2757d-0229-77b0-8aba-bf5bd2ab8dd0"
version: 1
title: "Architecture Design — T14 Estate toolkits (retrospective, 2026-11-28)"
project: "T14"
unit: "T14"
category: "architecture-design"
published_at: "2026-12-14T17:03:21.472909+00:00"
---

# Architecture Design — T14 Estate toolkits (retrospective, 2026-11-28)

## Context and boundary

T14 sits inside T13's tool platform: the boundary is the broker. In scope: the toolkit rows for the estate services, their bindings, effect classes and credential profiles, the probe-and-call publication rule, the zero-use report and the outage unbind. Out of scope: the broker itself, tool authoring and BYO (T15), the toolkit UI, any second registry, and the scientific toolkit's own delivery (#560). The live closure review `01a21ca3` is the acceptance record for this boundary.

## Aggregates, tables and actions

The aggregates are `toolkit` (key, service, status, version, `auth_adapter`, `content_hash`), `tool` (toolkit, tool, effect, idempotency, status), `tool_binding` (toolkit to credential profile) and `tool_call` (run, tool, status, destination answer). The actions are `toolkits.publish`, `tools.probe`, `tools.call`, `tools.usage` and the coding jobs path; the metering screen reads the usage report. The live record carried eight toolkits, five published tools and 28 calls at closure.

## Decisions

D1 broker-only: every call goes through `tools.call` and leaves one `tool_call` row; no direct path exists. D2 publication is proof: a toolkit is published only after a live probe (http 200) and one live call with a real destination answer. D3 scale discipline: `scientific_processor` is scaled up for its probe and call and scaled back, with receipts; the live absence of the row is open item 1, not a waiver. D4 zero-use is the exit input: the 30-day report names every published tool's call count. D5 outage: a failed probe disables the binding and a new call is refused 409 before any network call; in-flight runs finish. D6 credentials: sealed aliases and effect ceilings are owned by T13's dispatcher, never by the job.

## Acceptance

The SPEC_V2 §12 gate scored by `acceptance/programme/T14.toml`: probe and one live call per published toolkit (pass), `scientific_processor` scale (open item 1), zero-use report (pass), outage unbind and in-flight finish (pass). The live closure review records the same four clauses and the open item; the v4 rework re-closes on that record.

## Architecture artefacts

The seven A–D rows published from this pack: Stakeholder Map — T14 (Phase A); Driver/Goal/Objective Catalog — T14 (Phase A); Requirements Catalog — T14 (Phase A); Solution Concept Diagram — T14 (Phase A); Business Capability Map — T14 (Phase B); Data Entity/Data Component Catalog — T14 (Phase C); Technology Standards Catalog — T14 (Phase D). Each carries its document and the links declared in the pack; the index document is the Architecture Artefact Index — T14.
