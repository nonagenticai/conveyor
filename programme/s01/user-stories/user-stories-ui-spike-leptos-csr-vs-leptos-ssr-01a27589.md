---
document_id: "01a27589-abc3-704c-998e-c00f041b7d25"
version: 1
title: "User stories — UI spike — Leptos CSR vs Leptos SSR"
project: "S01"
unit: ""
category: "user-stories"
published_at: "2026-12-14T17:32:55.659818+00:00"
---

# User stories — UI spike — Leptos CSR vs Leptos SSR

## Personas

- **The spec owner** — SPEC §5.7 sets Leptos CSR as the prior and admits SSR only on a measured TTI above 2 s or an auth forcing condition, so the choice must rest on numbers.
- **The S12 UI builder** — builds `apps/web` and consumes the ADR's stack, bundle size, SSE client shape and performance targets.
- **The S2 skeleton implementers** — own the workspace, tenancy and auth; S2/D13 replaces the fixture OP with the real Keycloak `conveyor` realm.
- **The delivery coordinator** — closes tranche 0 and needs one recorded decision with the numbers that produced it.
- **The future maintainer** — reads the Measured table and the revisit triggers when a later Leptos release or a new screen questions the choice.

## Stories

- As the spec owner, I want the CSR prior tested by measurement on both hard screens, so that SPEC §5.7 is confirmed or overridden with evidence rather than opinion.
- As the S12 builder, I want one recorded stack decision, so that `apps/web` is not relitigated screen by screen.
- As the S12 builder, I want the measured TTI, bundle, first-render, drag and cold-build numbers, so that the size budget and performance targets are set from evidence.
- As the S2 implementers, I want the auth flow proven per stack, so that the real Keycloak integration starts from a known flow shape and a known cost.
- As the delivery coordinator, I want the spike deleted and the ADR kept, so that tranche 0 closes with one durable artefact and no dead code.
- As a future maintainer, I want explicit revisit triggers, so that the decision is reopened on evidence instead of drifting.

## Scenarios

- Given SPEC §5.7's rule, when both stacks were measured on the board, then interaction TTI at 4× CPU / Slow 4G was CSR 5426 ms (5408–5628) vs SSR 5736 ms (5705–5758), n=5, non-overlapping — SSR did not beat CSR on TTI.
- Given the same rule, when CSR auth-code + PKCE was exercised, then 3/3 login → board → logout cycles passed with the token in memory and a gated deep link — auth did not force cookies, so SSR lost on both required counts and CSR was chosen.
- Given the two stacks share one component tree, when the SSR board was loaded, then exactly one board fetch per page load was counted in 5/5 runs — the hydration double-fetch trap did not reproduce on Leptos 0.9.0-rc1.
- Given 500 cards in 10 lists, when first render was measured all-at-once, then SSR reached 1444 ms (945 ms virtualised) vs CSR 4726 ms (4726 ms) — SSR's paint win did not survive to interactivity.
- Given the §7 drag threshold of at least 95 % of frames at or under 16.7 ms, when the 2 s drag ran, then neither stack met it (CSR 80.0 %, SSR 76.5 %, 0 long tasks over 50 ms on both) — symmetric, so not a stack signal.
- Given the finished spike, when the ADR absorbed `RESULTS.md`, then the spike was deleted and `apps/web` was still absent.

## Verify

- `test -f docs/decisions/0001-ui-stack.md` and `grep -q '^## Decision' docs/decisions/0001-ui-stack.md` — the ADR exists with its decision.
- `grep -cE '^\| *[1-8] ' docs/decisions/0001-ui-stack.md` — prints 16, the 8 metrics × 2 stacks.
- `grep -qE '^## (Measured|Consequences)' docs/decisions/0001-ui-stack.md` — both sections present.
- `find . -path '*spikes*'` — prints nothing.
- `lsof -nP -iTCP:8791 -iTCP:8801 -iTCP:8802 -sTCP:LISTEN` — prints nothing.
- `cargo test -p conveyor-store seed_programme` — S01 is a tranche-0 project, `status: closed`, `measured_status: built`, `issues: []`.

## Links

- Plan: `docs/plans/slices/S01-ui-spike.md` §1, §5, §7.
- Decision: `docs/decisions/0001-ui-stack.md` — Accepted 2026-11-08.
- Consumers: S12 (`apps/web`), S2/D13 (the real Keycloak realm).

## Notes

Reconstructed for standard v4 on 2026-11-28 from the plan, the ADR and the register. S01 carries no issue and no PR; the plan is its build record.
