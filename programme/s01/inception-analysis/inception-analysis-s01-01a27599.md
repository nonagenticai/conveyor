---
document_id: "01a27599-b2de-7531-92c8-4de8a3fb4dcc"
version: 1
title: "Inception Analysis — S01"
project: "S01"
unit: "S01"
category: "inception-analysis"
published_at: "2026-12-14T17:44:10.230350+00:00"
---

# Inception Analysis — S01

## Current state

Measured 2026-11-07: `conveyor` is docs-only — the root holds `docs/` only, with no `Cargo.toml`, `crates/`, `apps/` or git history — and SPEC §5.2's `apps/web` is unpopulated. No Rust UI precedent exists anywhere in the estate: `agent`, `strata_ingest`, `strata_rag` and `template-rust-service` are headless HTTP services, and both frontends are SvelteKit (`fr` at SvelteKit 2.70 with 195 `+page.svelte` files). `rustup target list --installed` lists only `aarch64-apple-darwin`; `cargo-leptos` and `trunk` are absent and `cargo leptos` exits `no such command`; ports 8791, 8801 and 8802 are free. `cargo`/`rustc` are not on `PATH` without `source [redacted-path] the default toolchain is 1.98.0 and 1.99.0 is installed. SPEC §5.7 sets Leptos CSR as the prior: SSR is chosen only if measured TTI exceeds 2 s or the auth flow forces cookie-based SSR, and Dioxus is out of scope.

## Reuse sources

`fr` pinned at `6f7c509792b3ca1fc1fb00c198aebcec83f0af29` (2026-11-07), read for requirements rather than ported: the board page (column layout, drag targets, live move), the card cockpit (field list), `ProjectForm.svelte` (a validated-form shape) and the chat page plus `streamChat.ts` (SSE event names, ordering, history, tool calls). SPEC §6 supplies the board model — the list is the state, there is no `state` column — which the fixture mirrors. `plans/02-source-map/10-agent-patterns.md` §template-rust-service supplies `OpenApiRouter` and `AppState` for the axum wiring behind SSR, not sqlx or the template DB layer; the template repo is pinned at `0c7396a0130b3ed27904c03cce49d5415648f66f`. What is not carried: Svelte DnD libraries, stores, bindings and Zod schemas, SvelteKit load/auth code, and the fr API client.

## Build vs reuse

Build two throwaway spikes over one axum fixture (`:8791`, no DB or Docker): a Leptos CSR/WASM package and a Leptos SSR/`leptos_axum` package, sharing one component tree, with a minimum auth-code + PKCE fixture OP (CSR token in memory, SSR HttpOnly cookie guard). The board (500 cards, 10 lists, pointer and keyboard drag, SSE move without losing scroll or an in-flight drag) and the chat (token streaming, tool-call card, 50-message history) are built in both stacks. Reuse no DnD or virtual-list library; hand-roll pointer events and keyboard. The only durable artefact is `docs/decisions/0001-ui-stack.md` with an eight-metric × two-stack `## Measured` table; the spike is deleted, `apps/web` stays empty, and no workspace or `crates/*` change is made.

## Risks

- **SSR hydration double-fetch**: a resource awaited in a component body runs on the server and again on hydration. First check: count board fetches per page load — 1 is correct, 2 is the trap.
- **CSR auth and the SSE edge**: `EventSource` cannot send `Authorization`, so CSR needs a fetch + `ReadableStream` shim; record it as work, not a CSR failure, and note a BFF is SSR with extra steps. First check: run the logged-out deep link and the authenticated stream against the fixture.
- **WASM size drives TTI**: a dev build is roughly 10× larger and `trunk serve` injects live reload. First check: build `--release` with `wasm-opt`, serve the built `dist/` from a static server, and report gzip-9 bytes.
- **Version triad mismatch**: `leptos`, `leptos_axum` and `leptos_router` must share one minor. First check: pin them once in `[workspace.dependencies]` and compile both packages.
- **Fake SSE**: a precomputed list with a sleep is honest; polling or cached replay is not. First check: `curl -sN` shows monotonic `id:` 2 s apart and a MutationObserver counts the DOM change.
- **Unthrottled TTI**: localhost measures the machine, not the app. First check: every Lighthouse run uses 4× CPU / Slow 4G and prints the throttle values beside the number.
- **Spike joins the workspace**: a nested crate without its own `[workspace]` conflicts with S2's root. First check: the empty `[workspace]` table exists and the spike is deleted at the gate.
- **Eager versus virtualised race**: eager rendering beats windowing, so both stacks get both modes and the decision row is all-at-once.

Sources: docs/plans/slices/S01-ui-spike.md
