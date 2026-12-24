---
document_id: "01a275aa-efd8-77b2-bc8e-e67025a77213"
version: 1
title: "S04 — Project context diagram"
project: "S04"
unit: "S04"
category: "project-context-diagram"
published_at: "2026-12-14T17:51:23.343762+00:00"
---

# S04 — Project context diagram

## Context

The registry sits at the centre of the platform: every caller (console, agents, CLI) resolves actions from it. In the S04 context diagram the action registry is the central system, and the callers named around it are the console, agents and the CLI, each resolving the actions it needs from the registry.

## Affected organisation

The delivery team, the programme manager and the consumers of the served spec. The context diagram names these three affected groups for S04: the delivery team that builds the registry, the programme manager, and the consumers of the served spec.

## Affected systems

The action registry, the HTTP API, the MCP endpoint, the admin CLI and the external ingest — one declaration, five surfaces. The affected systems are exactly those five surfaces around the single declaration: the action registry, the HTTP API, the MCP endpoint, the admin CLI and the external ingest.
