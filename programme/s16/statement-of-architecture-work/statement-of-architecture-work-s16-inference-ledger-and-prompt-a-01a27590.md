---
document_id: "01a27590-dd6d-7357-82b3-5e4a23226202"
version: 1
title: "Statement of Architecture Work — S16 Inference Ledger and Prompt Audit (retrospective, 2026-11-28)"
project: "S16"
unit: ""
category: "statement-of-architecture-work"
published_at: "2026-12-14T17:37:56.569779+00:00"
---

# Statement of Architecture Work — S16 Inference Ledger and Prompt Audit (retrospective, 2026-11-28)

## Assignment

Deliver the architectural record for an inference ledger: every model call the conveyor makes becomes a durable, tenant-scoped row carrying the prompt's identity, the token counts and both prompt-cache classes, with a prompt audit over the three prompt surfaces. The assignment is retrospective — the product shipped on 2026-11-09 and this statement records the architecture it was built to, not one requested in advance.

## Scope

In scope: the Phase A–D artefact set, the data entities, the capture seam, the audit procedure and the retention decision. Out of scope: any screen (S12 builds both), the inference router and the billing service (this project reads their usage, it does not replace them), a tenant-authored prompt store, AI-driven prompt repair, kata tables and any cadence configuration table.

## Responsibilities

The programme architect authors the set under the standing delegation; the Architecture Board reviews it; the SRO is accountable for the cost-observability outcome; the platform engineer operates the capture seam and the ninety-day audit; the tenant admin consults on retention. The retrospective author is explicitly not the accepting role, so the separation of duties holds even though the same session wrote the product record.

## Acceptance criteria

The manifest's six requirements, each with its own check: the three tables exist with row-level security forced; a real external call's stored row matches the router's own usage field for field; the cache constraint refuses a hit with no read tokens; the audit is deterministic and only a high finding blocks a publish; no prompt action holds a process write; and the OpenAPI lock stays current.

## Contract

The delivery contract records the commitments this statement is accepted against: The delivery commits to the six requirements the Requirements Catalog states, each with its owning check in `acceptance/programme/S16.toml`, and to the boundary the Statement of Architecture Work draws: no screen, no cache endpoint, no cost event and no second writer. The retrospective nature of the contract is declared, not concealed. The review cites the published delegation, and the contract is live in the record before the close gate reads it.
