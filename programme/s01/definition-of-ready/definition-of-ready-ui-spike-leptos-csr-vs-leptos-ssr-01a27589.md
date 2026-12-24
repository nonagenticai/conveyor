---
document_id: "01a27589-ac45-7758-acb9-877f5a676d48"
version: 1
title: "Definition of ready — UI spike — Leptos CSR vs Leptos SSR"
project: "S01"
unit: ""
category: "definition-of-ready"
published_at: "2026-12-14T17:33:10.805465+00:00"
---

# Definition of ready — UI spike — Leptos CSR vs Leptos SSR

## Independent

The spike is throwaway and file-disjoint from the workspace: `spikes/web` carries its own empty `[workspace]` table and is never a member, and `apps/web`, `crates/*` and the workspace root are untouched. S01 has no incoming dependency (`depends_on: []`); its consumers are downstream — S12 for the UI build and S2/D13 for the real Keycloak realm.

## Negotiable

The outcome is fixed: one recorded CSR-versus-SSR decision carrying the measured numbers, per SPEC §5.7 and the §8 S1 gate. The mechanics were the negotiable part and were settled by the plan: which two screens, the fixture's four routes, all-at-once as the decision configuration with virtualised as a sub-row, and auth as a pass or forcing condition rather than a latency race.

## Valuable

It removes the named risk that S12 builds `apps/web` on the wrong stack or relitigates the choice per screen. It also prices the decision: the authenticated SSE shim, the 790 KiB raw / 291 kB gzip-9 bundle, the re-login on reload, and the server binary and CSRF surface that CSR avoids.

## Estimable

The plan names every file, command and port, and every build step is at most one day (14 steps). The measurement is bounded: 8 metrics × 2 stacks, five runs for the decision-bearing rows, median with min–max, and one fixture reused per run.

## Small

One slice, one decision, one fixture and two packages. There is no issue and no PR — the plan is the build record — and the deliverable shrinks to one ADR at the end because the spike is deleted.

## Testable

The §7 gate is executable and all-must-be-true: 16 measured rows, `## Decision`, `## Consequences`, no `spikes` path, `apps/web` absent, and no listening port on 8791, 8801 or 8802. Every metric row names the command that produced it, so any number is re-derivable while the spike exists.

## Dependencies

- blocked-by: none — `depends_on: []`.
- blocks: nothing formally; S12 consumes the ADR before building `apps/web`.
- related: SPEC §5.7 (the prior and the forcing conditions), SPEC §8 S1 (the gate), CONTRACT §11 (the ADR is the only durable artefact).
- consumed by: the S2/D13 Keycloak work, which inherits the fixture OP's flow shape and the SSE shim cost.

## Links

- Plan: `docs/plans/slices/S01-ui-spike.md` §2, §3, §7.

## Notes

- This document records no project-specific readiness rule beyond the six INVEST tests in `docs/plans/03-DELIVERY.md`.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
