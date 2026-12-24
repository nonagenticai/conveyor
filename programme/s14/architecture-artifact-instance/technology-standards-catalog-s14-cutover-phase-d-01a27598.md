---
document_id: "01a27598-5ce0-705c-a03a-22d7d932e6e8"
version: 1
title: "Technology Standards Catalog — S14 Cutover (Phase D)"
project: "S14"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:42:35.384858+00:00"
---

# Technology Standards Catalog — S14 Cutover (Phase D)

## Metadata

Type: technology standards catalogue. Version 1, retrospective at tranche 11 (2026-11-28). Owner: the programme architect; reviewer: the Architecture Board. Phase D, HLD plateau, project S14.

## Entries

The service is the repository's Rust archetype on 8930; the database is Postgres 18 reached only through PgBouncer with a separate migrate role; ingress is the istio hostNetwork gateway behind a Cloudflare tunnel; identity is the conveyor Keycloak realm with dev-auth refused.

## Links

Reuses the Business Capability Map: the standards exist to keep the two capabilities — cutover and rollback — provable on the estate's own patterns rather than bespoke ones.

## Document

The catalogue is the reference the deployment manifests are read against. It records the two rules a future change must not break: the service never opens a direct database connection, and no path re-points the legacy host.
