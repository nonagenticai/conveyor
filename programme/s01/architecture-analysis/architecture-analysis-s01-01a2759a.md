---
document_id: "01a2759a-2671-757d-83e2-91eb36bf6599"
version: 1
title: "Architecture Analysis — S01"
project: "S01"
unit: "S01"
category: "architecture-analysis"
published_at: "2026-12-14T17:45:25.066590+00:00"
---

# Architecture Analysis — S01

## Current state

`conveyor` was docs-only on 2026-11-07 — no `Cargo.toml`, `crates/`, `apps/` or git history — and no Rust UI precedent existed: `agent`, `strata_ingest`, `strata_rag` and `template-rust-service` are headless HTTP services, and both existing frontends are SvelteKit (fr at SvelteKit 2.70 with 195 `+page.svelte` files). The toolchain measured only `aarch64-apple-darwin` installed, `cargo-leptos` and `trunk` absent, `cargo leptos` exiting `no such command`, ports 8791/8801/8802 free, and Rust 1.98.0 as default with 1.99.0 installed but not on PATH without `source [redacted-path] The slice builds one axum fixture server on 8791 serving a 500-card/10-list board and an SSE chat, then both hard screens twice — Leptos CSR/WASM on 8801 and Leptos SSR on 8802 — with minimum auth-code + PKCE against a local fixture OP. The gate is that the decision is recorded with the measured numbers, not that a UI stack is adopted.

## Options considered

The decision is a measured contest between Leptos CSR/WASM and Leptos SSR, with CSR as the prior because the app is authenticated with no SEO need and SSR's hydration/double-fetch bugs are the known trap; SSR wins only if measured TTI exceeds 2 s or the auth flow forces cookie-based SSR, and Dioxus is admitted only if the phase-2 flow editor forces it. The measurement protocol is eight metrics per stack — interaction TTI under 4× CPU/Slow-4G throttling, gzip-9 bundle, 500-card first render, drag frames, SSE-to-DOM latency, five-minute memory, cold build and auth — from five runs per stack, median plus min/max. All-at-once 500-card rendering is the decision configuration and virtualised rendering the fallback, because an eager-CSR versus windowed-SSR race would decide the wrong question. The ADR is the only durable artefact and the spike is deleted after its `## Measured` table is spliced in.

## Risks

SSR hydration double-fetch is the first trap: a resource awaited in a component body runs on the server and again on hydration, so board fetches per page load are counted (1 correct, 2 the trap) and the raw number is recorded. Auth versus SSE is the second: SSR needs HttpOnly cookie plus CSRF, while CSR cannot set `Authorization` on `EventSource` and needs a fetch + `ReadableStream` shim, measured as work rather than as a CSR failure. WASM size drives TTI, so only `--release` + `wasm-opt` builds served from a static server are measured, never a dev build or `trunk serve`. The remaining traps are the `leptos`/`leptos_axum`/`leptos_router` one-minor triad, fake SSE (pacing proved with `curl -sN` and a MutationObserver, not a fired handler), unthrottled localhost TTI, the eager-versus-windowed race, the spike auto-joining the next workspace root, and SSR's double compile with server-only deps behind `#[cfg(feature = "ssr")]`.

## Dependency map

`depends_on` is empty: S01 is the first slice, and S02 reserves `apps/web` as a dependency-free placeholder while S12 later builds the UI. The gate depends on the ADR's 16-row measured table (8 metrics × 2 stacks), a recorded `## Decision`, the spike deleted and `apps/web` still empty. The spike must opt out of any future workspace with an empty `[workspace]` table because S02's root `Cargo.toml` auto-detects nested crates, or the next build fails with multiple workspace roots. The downstream edges are therefore S01 → ADR 0001 → S02 (placeholder only) and S01 → S12 (the UI buildout), and the spike itself has no successor by design.

Sources: docs/plans/slices/S01-ui-spike.md
