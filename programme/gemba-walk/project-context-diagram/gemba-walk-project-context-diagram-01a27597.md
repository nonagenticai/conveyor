---
document_id: "01a27597-7983-762f-b6a1-269994a0b07b"
version: 1
title: "GEMBA-WALK — Project context diagram"
project: "GEMBA-WALK"
unit: ""
category: "project-context-diagram"
published_at: "2026-12-14T17:41:36.126539+00:00"
---

# GEMBA-WALK — Project context diagram

## Context

The walk sits inside the conveyor's existing runtime. A browser at `https://game.nonagentic.ai/`
reaches Cloudflare, the `cloudflared-apps` tunnel and the istio gateway, then the `conveyor`
service. The same service serves the operator UI at the operator origin and the API on both hosts,
so the walk's API calls are same-origin. Keycloak at `auth.nonagentic.ai` (realm `conveyor`) issues
the token through the `conveyor-game` public client; the API accepts `azp ∈ {conveyor-web,
conveyor-game}` against the `conveyor` audience. The programme record, the action registry, the read
models and the SSE topics are the same ones the operator UI uses.

## Affected organisation

The owner and sponsoring group decide primacy; the SRO accepts the benefit and the P6 evidence; the
programme office owns the plan, the registers and the issue queue; the delivery seats (Product
owner, Programme, Owner, Reviewer) use the client; the Architecture Board reviews the architecture
set and records one compliance level; platform and security own the host, the identity client and
the headers; the BCM owns the benefit profile and the transition measurement; accessibility and UX
own the keyboard and contrast budget. The requester never approves its own gate.

## Affected systems

- `apps/walk` — the static client, its router, sheets, world, auth, API, forms and Playwright suite.
- `crates/api` — the host dispatch, the router-level game-host gate, `/config.json` per host and the `/walk` 308.
- `crates/auth` — the optional game client id and the two-id `azp` allowlist.
- Keycloak realm `conveyor` — the `conveyor-game` public client, its redirect set, web origin, PKCE and audience mapper.
- gitops `strato` — the tunnel ingress, the `conveyor-public-vs` host and the deployment env.
- The programme record — the project, its documents, contracts, reviews, registers and gates.
- The census and instrument — `docs/evidence/walk-census.json`, `walk-coverage.json` and `scripts/build-walk-coverage.py`.
