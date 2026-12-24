---
document_id: "01a2758d-5f43-7240-9995-ea2b0f1a4161"
version: 1
title: "T19 — Technology standards"
project: "T19"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:37:50.615692+00:00"
---

# T19 — Technology standards

## Metadata

Type catalog; phase D; plateau hld; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a20c80-b9b8-7214-abc6-f2c4f75a1fc1; artefact 01a20cde-d6bd-7cfe-88ad-42a1e6db30a7, status approved; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.

## Entries

The standards are the repository's own, not new choices: PostgreSQL 18 with the typed migrations ledger, the Rust action API with unversioned routes, the existing event and job outbox, the SvelteKit console and its Playwright suite, and the governed-asset standard for minutes. The slice adds the meetings.* action family and five tables but no platform of its own; the agent front end uses the declared MCP surface and human decisions may arrive over Telegram, both writing the same approval_decision rows.

## Links

Derives from SPEC_V2 §6.8 and §10.2, the T19 row at §12, docs/plans/T19-decision-forums.md §6–§8, and the repository's engineering standards. The acceptance instrument is acceptance/programme/T19.toml, and the contracts 01a20ce0-5183-776c-84bd-327f2301b19b and 01a20cea-91bb-77f4-a880-044c90bb5f0e record the live governance.

## Document

The catalog fixes the technology envelope and the verification tools together, because a standard that cannot be checked is a preference. Each row names the adopted platform or repository standard and, where applicable, the test that proves the slice uses it. The refusals stand: no chat platform, no transcript store, no AV integration, no calendar dependency, no LLM decision path and no second decision store; an ICS feed remains a read of meeting_attendance.
