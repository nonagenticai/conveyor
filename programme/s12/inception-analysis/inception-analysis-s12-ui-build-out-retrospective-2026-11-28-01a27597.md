---
document_id: "01a27597-da89-74bb-af5d-b32325ba4a90"
version: 1
title: "Inception Analysis — S12 UI Build-out (retrospective, 2026-11-28)"
project: "S12"
unit: ""
category: "inception-analysis"
published_at: "2026-12-14T17:42:01.435502+00:00"
---

# Inception analysis

## Current state

At inception the app was a shell with a few screens and no coverage rule; the plan's screen table and the parity contract came later. The build delivered 22 declared rows, the action client, the SSE channels and the Playwright suite on the real binary. The plan's own amendment of 2026-11-09 records the process view and the process map as late additions.
## Reuse sources

The served action registry, the read models of S05–S20, the approval primitive, the parity contract and the OIDC helper. Reuse is the reason the app owns no store: a second read path would fork what the slices serve.
## Build vs reuse

Build the shell, the screen modules and the suite; reuse every read model and every write action. The accessibility pass is one review after the last screen, not a per-screen component library. The V2 destinations are T18's build, not S12's.
## Risks

The inception analysis named the risk of rebuilding S05–S11's components inside S12 and the risk of a mocked suite. Delivery honoured the first by one component per first-needing screen; the second by the real-binary harness. The spec-state gap was measured and repaired by #965 at `9ef678e0f`; no risk remains open on the suite.
