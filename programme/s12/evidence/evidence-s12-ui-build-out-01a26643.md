---
document_id: "01a26643-2e9f-7591-b0ea-257dae2637c1"
version: 1
title: "Evidence — S12 UI build-out"
project: "S12"
unit: "S12"
category: "evidence"
published_at: "2026-12-11T18:13:32.614460+00:00"
---

# Evidence

## Claim

S12 delivers the web app over the served actions; both halves of its gate are met — the coverage half by the signed parity contract, the state half at `9ef678e0f` by #965's repair.

## Evidence

46 screen modules under `apps/web/src/screens`; 52 Playwright specs at `9ef678e0f`, 22 of them for the declared screens including screen 16's `eval-run.spec.ts`; the action client in `apps/web/src/api.rs`; the signed parity contract (1300 rows; used 218, rare 295, unused 543, dropped 244) with its native map present; the real-binary harness in `apps/web/playwright.config.ts`.

## Verification

`python3 scripts/check-parity.py --require-native` reports the signed contract and its native map; the suite runs with `npx playwright test` against the real binary and a seeded database; the per-spec audit at `9ef678e0f` is the instrument for the gate's state half; the compile verdict is the repository's preflight.

## Links

`docs/plans/slices/S12-ui-buildout.md`, `acceptance/programme/S12.toml`, the parity contract under `parity/`, and the screen modules and specs the catalog names.

## Gap

None open in code. The record's two closure packages (`closed_without_closure_review`, `closure_outputs_undeclared`) clear when the factory declares and publishes this pack's closure review (steps 3 and 8) and decides the closure gate (step 11); four empty-state tests are dev-auth-gated, which is the gate command's own mode.
