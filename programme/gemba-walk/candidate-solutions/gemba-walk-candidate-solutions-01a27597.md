---
document_id: "01a27597-7387-7131-b7f8-d531c9f1795b"
version: 1
title: "GEMBA-WALK — Candidate solutions"
project: "GEMBA-WALK"
unit: ""
category: "candidate-solutions"
published_at: "2026-12-14T17:41:32.929950+00:00"
---

# GEMBA-WALK — Candidate solutions

## Candidates

- **C1 a separate client at `https://game.nonagentic.ai/`** — a static tree served by the existing image and service, a second host on the same API, its own public Keycloak client, router, sheets, world and Playwright suite.
- **C2 a game mode inside `apps/web`** — the same frame loop and world embedded in the operator bundle, one release cadence for both surfaces.
- **C3 promote the local mock** — serve the 7 MB mock as the client, wiring its views to the API after the fact.
- **C4 do nothing** — keep the operator UI and the mock as a design reference.

## Criteria

The candidates were judged on contract fidelity (does every read and write go through the existing
registry and show the server's refusal?), measurability (can parity be proven by an instrument
rather than prose?), identity isolation (does the game get its own redirect set and session policy
without duplicating users?), cost (runtime, release cadence and operational surface), reversibility
(can primacy be granted or withdrawn without a backend change?), and accessibility (can every
capability be keyboard-operated and read by assistive technology?).

## Options rejected

C2 was rejected because a frame loop in the operator bundle couples two surfaces to one release and
makes the engine spike unmeasurable; it also gives the game no product URL or identity client. C3
was rejected because the mock has no auth, no registry and fixtures; promoting it would make the
coverage record lie and would need a second backend to keep. C4 was rejected because it leaves the
UI-independence question on assertion and gives the owner no evidence for primacy. C1 is the only
candidate that meets all six criteria; its cost is a second shell, auth flow and browser suite,
controlled by the frozen census, the per-destination specs and the contract test per write.
