---
document_id: "01a2759a-55a0-72cc-b331-feeccf575a3c"
version: 1
title: "Architecture Design — S01"
project: "S01"
unit: "S01"
category: "architecture-design"
published_at: "2026-12-14T17:45:36.670342+00:00"
---

# Architecture Design — S01

## Context and boundary
S01 is the UI-stack spike that decides whether S12 builds the UI as Leptos CSR/WASM or Leptos SSR, with the decision recorded as an ADR and the spike deleted. It starts from a docs-only `conveyor` measured 2026-11-07 — no `Cargo.toml`, `crates/`, `apps/` or git history — with no Rust UI precedent, only `aarch64-apple-darwin` installed, `cargo-leptos` and `trunk` absent, and ports 8791/8801/8802 free. The gate is SPEC §8 S1: the decision is recorded with the measured numbers. In scope are one axum fixture server, a 500-card/10-list board with drag and SSE, a chat screen with token streaming and a tool-call card, both stacks built twice, auth-code + PKCE against a local fixture OP, `spikes/web/RESULTS.md` and `docs/decisions/0001-ui-stack.md`; out of scope are real Keycloak, authz beyond one logged-in gate, styling fidelity below 1280 px, every other screen, i18n, adopting a DnD or virtual-list library, and any change to the workspace or `apps/web`.

## Aggregates, tables and actions
The slice adds no table, action, event or module; its measured surface is a throwaway fixture and two spike packages. The fixture contract is deterministic and DB-free: `GET /api/boards/demo` returns ten lists and 500 cards with `{id, list_id, title, position, version}`; `GET /api/events?board=demo` is a `text/event-stream` emitting `event: card.moved` every 2 seconds and honouring `Last-Event-ID`; `GET /api/chat/history` returns 50 messages; `GET /api/chat/stream` emits 80 `token` events at 25 ms, then `tool_call`, then `done`; and `GET /health` returns `ok`. The three packages are `fixture`, `csr` and `ssr` under `spikes/web`, with an empty `[workspace]` table so the spike opts out of any future workspace root, and the CSR site is static on 8801 while SSR runs the built binary on 8802. The product's `apps/web` remains a dependency-free placeholder, which is part of the acceptance rather than an omission.

## Decisions
S1-D1 makes the ADR the only durable artefact and deletes the spike; S1-D2 makes all-at-once 500-card rendering the decision configuration with virtualised rendering as the fallback; S1-D3 makes interaction TTI the decision number with Lighthouse `interactive` supplementary; S1-D4 treats auth as a pass/forcing-condition rather than a latency race; and S1-D5 puts Dioxus out of scope because SPEC §5.7 admits it only for the phase-2 flow editor. The prior is CSR because the app is authenticated with no SEO need, and SSR is chosen only if measured TTI exceeds 2 seconds or the auth flow forces cookie-based SSR; a tie, or a loss on both, is CSR. The ADR skeleton fixes Context, Options, Measured (8 rows × 2 stacks), Decision, Consequences and Revisit triggers, and the measured table is spliced from `RESULTS.md` before the spike is deleted.

## Acceptance
The gate is executable and requires all of: 16 rows matching `^\| *[1-8] ` in the ADR (8 metrics × 2 stacks), a `## Decision` section, `## Measured` or `## Consequences`, the spike gone, `apps/web` still absent, zero paths matching `*spikes*`, no `spikes` in `git status`, and ports 8791/8801/8802 free. The eight metrics are throttled interaction TTI under 4× CPU / Slow-4G (CSR fails above 2000 ms), gzip-9 bundle bytes, 500-card first render p50, drag frames (≥95% ≤16.7 ms and no task >50 ms), SSE-to-DOM p95 ≤100 ms over 30 events, five-minute memory (>300 MB or >3× card nodes is a signal), cold release build (>10 minutes is a loop warning), and auth flow shape including whether SSE needs a fetch-stream shim. Five runs per stack are taken on the same machine with the same fixture and fresh servers, and the median plus min/max is recorded; ambiguous numbers mean repeating the spike, not adjudicating. An SSR decision must quote a TTI above 2000 ms or the auth forcing condition and cite the `## Measured` row.

## Architecture artefacts
The durable architecture artefact is `docs/decisions/0001-ui-stack.md`, whose `## Measured` table absorbs the 16-row `RESULTS.md` table before `spikes/web` is deleted; the spike is evidence, not a product artefact. The ADR records the options (CSR, SSR), the measured numbers and the command that produced each, the decision, its consequences and its revisit triggers. No typed `architecture_artifact` row, diagram or model is recorded by this plan; the ADR is the whole design record, and `apps/web` stays empty so S02 reserves the placeholder and S12 later builds the UI.

Sources: docs/plans/slices/S01-ui-spike.md
