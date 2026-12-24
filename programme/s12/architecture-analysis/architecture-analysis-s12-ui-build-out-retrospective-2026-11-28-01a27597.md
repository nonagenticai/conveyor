---
document_id: "01a27597-d835-74ce-8159-d089f8d14472"
version: 1
title: "Architecture Analysis — S12 UI Build-out (retrospective, 2026-11-28)"
project: "S12"
unit: ""
category: "architecture-analysis"
published_at: "2026-12-14T17:41:59.563196+00:00"
---

# Architecture and analysis pack

## Current state

The app exists as 46 screen modules under `apps/web/src/screens`, served by the conveyor binary as wasm; 52 Playwright specs exist at `9ef678e0f`, 22 of them for the plan's screen rows. The action client in `apps/web/src/api.rs` resolves the served registry and posts invocations; SSE channels update the views. The parity contract is signed and its native map present, and the suite runs the real binary.
## Options considered

The alternative to a Leptos app over the action registry was a server-rendered admin, refused because the same actions must be callable from the web, the agent front end and MCP, and a second rendering stack would fork the write path. A mocked-API test harness was refused because a green run would then mean nothing; the real binary with a seeded database is the standard.
## Risks

The measured risk was a screen that loses a state and still passes its suite: the audit found three specs asserting only the happy path and eight missing one state. #965's repair at `9ef678e0f` removed the measured gap; the suite itself is now the check, and a screen that loses a state fails it. The other risks are a screen reading the database directly, closed by the action client being the only write path, and a fixture-backed production screen, refused by the harness and the parity check.
## Dependency map

S12 needs S01 (the shell and actions), S02 (auth), S04 (the action contract), S05–S11 (the read models and screens it renders), S17 and S18 (the benchmark and improvement views). The cutover is S14's, which reuses the same suite. No edge is open construction.
