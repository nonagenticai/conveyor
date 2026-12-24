---
document_id: "01a27598-7310-77e7-906b-f808df11bd47"
version: 1
title: "Inception Analysis — S14 Cutover (retrospective, 2026-11-28)"
project: "S14"
unit: ""
category: "inception-analysis"
published_at: "2026-12-14T17:42:40.397345+00:00"
---

# Inception Analysis — S14 Cutover (retrospective, 2026-11-28)

## Current state

Before the cutover the agent platform's conveyor path ran through fr, requirements_management and a Planka board, with an n8n flow layer above them. The source map measured fr at 86 domain tables, Planka test-only, and n8n at 348 flows with 332 active — a surface too large to port row by row, which is why D7 refuses data migration.

## Reuse sources

The cutover reuses the estate's service archetype (Rust, one image, port 8930), the PgBouncer pattern, the istio hostNetwork ingress, the Keycloak realm pattern and the Cloudflare tunnel. The programme's own rows are the only data; the seed is the only writer.

## Build vs reuse

Build: the service, its action registry, the native harness and the parity map — these are the programme's own product. Reuse: identity, ingress, registry, database and the deployment pipeline. Do not build: a second identity realm, a second ingress path, or a migration for data that D7 discards.

## Risks

The archived repository owned the name, so the rename had to precede any create; the legacy host had to keep serving until decommission or a request could split between two writers; and the rollback had to be rehearsed before the point of no return, because after `dropdb` there is no return.
