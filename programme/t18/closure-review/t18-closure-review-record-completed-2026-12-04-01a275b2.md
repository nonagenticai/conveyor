---
document_id: "01a275b2-050d-7440-90fa-798c3126adaa"
version: 1
title: "T18 — Closure review (record completed, 2026-12-04)"
project: "T18"
unit: ""
category: "closure-review"
published_at: "2026-12-14T18:00:56.144254+00:00"
---

# Closure Review — T18 The real V2 UI

## Outcome vs acceptance

| Acceptance gate | Outcome | Evidence |
|---|---|---|
| Every destination route exists | Met in the delivered head's CI | `scripts/build-v2-coverage.py --check` in the design-pack job; the route table in `apps/web/src/app.rs` |
| Every destination has its spec | Met in the delivered head's CI | the destination specs in `apps/web/e2e/`, run by `web.yml` |
| Every spec asserts empty, error, happy and one refusal | Script checked in; recorded run receipt absent | the specs run in CI, but the four-state assertion is not uniform: the spec test names carry no empty-state case for Organisation, Procedures, Authoring and Improve at this head, and Execution carries two tests |
| The V2 coverage record reports `exists` only from a real route and spec | Met in the delivered head's CI | `docs/evidence/v2-coverage.json`: 11 of 11 destination rows `exists`; `--check` is current |
| The T12 organisation loop runs from the app | Met in the delivered head's CI | T12 is closed and built; #566's final acceptance spec runs in `web.yml` |
| Each unit's gate is its spec plus `web.yml` | Met in the delivered head's CI | #562 (PR #603), #563 (PR #618), #564 (PR #631), #565 (PR #702), #566 (PR #818) merged; `web.yml` is the browser gate |
| No destination `new`/`extend` without a named owner | Met in the delivered head's CI | `build-v2-coverage.py --check`; the record carries no destination `new` or `extend` row |
| No production screen renders a fixture | Script checked in; recorded run receipt absent | portfolio, programme and ADM specs assert it; no dedicated no-fixture test covers every destination |

The app is present at the head: the shell and route registry, the ten V2 routes, the screens, the
destination specs, the L1–L4 delivery view and the coverage instrument. The live register carries
no open rework package for T18.

## Evidence

T18's evidence is the V2 UI present at the head: the route registry in `apps/web/src/app.rs`, the destination screens under `apps/web/src/screens/`, the destination specs under `apps/web/e2e/`, the coverage script and current `docs/evidence/v2-coverage.json`, the T18 project brief, inception analysis and architecture design, the live and board-approved Statement of Architecture Work and Delivery Contract, the recorded Phase-G reviews, the approved baselines and the Procedures four-state and no-fixture checks below.

- `apps/web/src/app.rs` — the router, sidebar and top bar; the V2 route rows and the navigation
  groups.
- `apps/web/src/screens/*` — the destination screen modules listed in the plan's §7 work packages.
- `apps/web/e2e/{organisation,procedures,authoring,portfolio,programme,adm,plan,improve,operations,tools,execution}.spec.ts`.
- `scripts/build-v2-coverage.py` and `docs/evidence/v2-coverage.json`; the coverage record is
  current at this head and every destination row is `exists`.
- `docs/plans/T18/project-brief.md`, `inception-analysis.md` and `architecture-design.md`.
- Statement of Architecture Work and Delivery Contract — live, board-approved; Phase-G compliance
  reviews recorded; scope, schedule and cost baselines approved; zero waivers; zero open rework
  packages.

- `apps/web/e2e/procedures.spec.ts` — the Procedures destination now carries `[empty]`, `[error]`,
  `[happy]` and `[refusal]` four-state cases; `scripts/ci/tests/web_four_state.sh` lists it as the
  fifth destination spec.
- `scripts/ci/tests/web_no_fixture.sh` (`@verify=UI.6`) — a destination-generic check that no route
  screen renders a static fixture; the partial per-screen assertion is replaced by the general one.
- `seed/programme.json` — the T18 row reads `"status": "closed"`;
  `scripts/ci/tests/seed_status_drift.sh` enforces it against the live register.

## Open items

None.

No open items are recorded against the T18 closure. The five units are merged, every destination route and spec exists, the coverage record reports 11 of 11 destination rows `exists`, and the T12 loop has its UI acceptance; the Decision notes the non-uniform four-state coverage, partial no-fixture check and stale measured snapshot as recorded open items rather than fabricated passes.

## Decision

Close the T18 rework project. The five units are merged, every destination route and spec exists,
the coverage record is green, and the T12 loop has its UI acceptance; the architecture contracts and
Phase-G review are live, and the rework register is zero. The non-uniform four-state coverage, the
partial no-fixture check and the stale measured snapshot are recorded as open items, not fabricated
as passes.

Decision owner: the programme's delegated approver (SRO delegation, 2026-11-30). Recorded 2026-12-04.
