---
document_id: "01a27589-ac94-7692-8c14-20b27854e44f"
version: 1
title: "Definition of done — UI spike — Leptos CSR vs Leptos SSR"
project: "S01"
unit: ""
category: "definition-of-done"
published_at: "2026-12-14T17:33:10.101854+00:00"
---

# Definition of done — UI spike — Leptos CSR vs Leptos SSR

## Acceptance criteria

| Criterion | Verify |
|---|---|
| CSR vs SSR decided on the measured numbers | 16 rows in the ADR's Measured table (`grep -cE '^\| *[1-8] ' docs/decisions/0001-ui-stack.md` prints 16) and a Decision naming TTI 5426 vs 5736 ms |
| Both screens built twice from one component tree | board and chat each served and measured on `:8801` (CSR) and `:8802` (SSR), from one shared `spikes/web/shared/ui.rs` |
| Fixture deterministic and DB-free | 500 cards in 10 lists; `card.moved` every 2 s with monotonic `id:`; 50-message history; 80 tokens then `tool_call` then `done`; `/health` returns `ok` |
| Auth proven per stack | `node /tmp/s1-tools/auth.js http://[redacted-ip]:8801 3` and the same on `:8802` — 3/3 each; CSR token in memory, SSR HttpOnly `s1_session` plus CSRF |
| The decision's costs named | ADR Consequences: SSE shim, bundle 790 KiB raw and 291 kB gzip-9, re-login on reload, no server binary |
| Spike deleted, ADR kept | `test ! -e spikes`; `find . -path '*spikes*'` prints nothing; `test -f docs/decisions/0001-ui-stack.md` |
| `apps/web` unpopulated by S01 | `test ! -e apps/web` at closure; S12 populated it later |
| Ports released | `lsof -nP -iTCP:8791 -iTCP:8801 -iTCP:8802 -sTCP:LISTEN` prints nothing |

## Evidence at completion

`docs/decisions/0001-ui-stack.md` — Status Accepted, 2026-11-08 — carries the 8 × 2 Measured table with the command per row, the Decision (CSR), Consequences and Revisit triggers. The register carries S01 as tranche 0, `status: closed`, `measured_status: built`, `issues: []`. The spike and its `RESULTS.md` were deleted after the ADR absorbed their table (S1-D1, CONTRACT §11). Metrics 5 (SSR) and 6 (both) were not measured, and metric 4 missed its threshold on both stacks; all three are stated in the ADR.

## Repo gate

The plan §7 executable block was the gate and every condition held: 16 rows, `## Decision`, `## Consequences`, no spike, `apps/web` absent, ports free, no `spikes` trace. S01 landed no PR, and its Rust was throwaway and deleted, so no continuous compile gate covers it; the repository's preflight and PR CI remain the standing gate for what survives, which is documentation.

## Merge and closure

There was no unit issue, branch or PR — the plan is the build record and the slice closed at tranche 0 on the executable gate. Closure is the decision itself: one ADR, one stack, the spike gone and `apps/web` left to S12. The revisit triggers in the ADR are how the decision comes back, not a re-plan.

## Links

- Plan §7, §8, §9, §10; ADR `docs/decisions/0001-ui-stack.md`.
