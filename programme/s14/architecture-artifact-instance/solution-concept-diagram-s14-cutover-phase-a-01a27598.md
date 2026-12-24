---
document_id: "01a27598-49fc-7595-84a1-4c99219b5a42"
version: 1
title: "Solution Concept Diagram — S14 Cutover (Phase A)"
project: "S14"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:42:33.189516+00:00"
---

# Solution Concept Diagram — S14 Cutover (Phase A)

## Metadata

Type: solution concept. Version 1, retrospective at tranche 11 (2026-11-28). Owner: the programme architect; reviewer: the Architecture Board. Phase A, PSA plateau, project S14.

## Entries

One host reaches one service: Cloudflare tunnels to the istio gateway on the control plane, the service listens on 8930 in the conveyor namespace, PgBouncer fronts the Postgres primary, and the Keycloak realm issues both the browser and the service-account tokens.

## Links

Reuses the Stakeholder Map: the concept is drawn from the seats' concerns, and the release manager's seat is the one that proves each hop with a live probe rather than a diagram claim.

## Document

The diagram records the deployed shape the native harness probes. It deliberately shows no data path from the legacy systems: D7 makes the conveyor start empty, so the only migration is the seed and the programme's own rows.
