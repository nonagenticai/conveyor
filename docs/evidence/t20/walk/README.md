# T20 walk proof — the `apps/walk` Organisation destinations (#3191)

Machine-readable receipt: [`receipt.json`](receipt.json).

- **Code head of record:** `f40b53d5137c69f430e5a74c0ef097727632ee6a` (the commit that adds the
  view-preset state and assertion; the receipt commit changes only this evidence tree and the
  harness, and `receipt.json` carries the sha256 of every walk file it measured).
- **Run:** local Playwright run on 2026-12-21, 9/9 passed in 13.4 s, through the same suite route
  as `.github/workflows/walk.yml:349-358`:

```bash
cd apps/walk
PLAYWRIGHT_CHANNEL=chromium DEV_AUTH_TOKEN=dev:alice E2E_PRESENCE_CLAIM=1 \
  npx playwright test \
  e2e/portfolio-organisation/org-chart.spec.ts \
  e2e/portfolio-organisation/raci.spec.ts \
  e2e/portfolio-organisation/seat.spec.ts
```

The walk app was served directly from the worktree at the head (`apps/walk/dev-server.mjs`, no
build step). The API server was the prebuilt local main binary
(`/private/tmp/t18-3141-bin/conveyor`, 327,535,592 bytes); `git diff
ae6c9ae6f5..6f9428ac72 -- crates apps/server apps/walk migrations Cargo.toml Cargo.lock fixtures
scripts/db-roles.sql` is empty, so its server/action/store/migration source is identical to the
delivery base `6f9428ac72`.

## Route parity

| Route | Router (`apps/walk/src/router/routes/portfolio-organisation.js`) | Feature (`apps/walk/features/organisation.feature`) | Executed spec | Tests |
|---|---|---|---|---|
| `/organisation/chart` | row maps `walk`/`app` to `e2e/portfolio-organisation/org-chart.spec.ts` | `@route=/organisation/chart` scenario | `apps/walk/e2e/portfolio-organisation/org-chart.spec.ts` | 4 passed |
| `/organisation/raci` | row maps `walk`/`app` to `e2e/portfolio-organisation/raci.spec.ts` | `@route=/organisation/raci` scenario | `apps/walk/e2e/portfolio-organisation/raci.spec.ts` | 3 passed |
| `/organisation/positions/:id` | row maps `walk`/`app` to `e2e/portfolio-organisation/seat.spec.ts` | `@route=/organisation/positions/:id` scenario | `apps/walk/e2e/portfolio-organisation/seat.spec.ts` | 2 passed |

## Per-destination executed test names and states

### `/organisation/chart` — 4 tests

| Test | States |
|---|---|
| the chart renders the graph and a node is a URL | happy, node-is-url, ancestors-and-authority |
| a scope with no seat says what would create one | empty |
| a malformed scope is the server's 422 naming scope_id | refusal |
| a failed chart read is the problem panel | error |

### `/organisation/raci` — 3 tests

| Test | States |
|---|---|
| the matrix renders and a second A is refused with the server's code | happy, refusal |
| an empty matrix is the exact message | empty |
| a failed matrix read is the problem panel | error |

### `/organisation/positions/:id` — 2 tests

| Test | States |
|---|---|
| a seat page shows its chain and an unknown id is a not-found state | happy, chain, refusal, unknown-id |
| entering a seat changes the view preset only, never a privilege | happy, view-preset |

Plan §7 asks each destination's spec for empty, error, happy and one refusal. Chart and RACI
exercise all four from the executed test names. The seat spec leaves two states unexercised; they
are recorded as exact NOT-RUN gaps in `receipt.json` (`gaps[]`), never claimed:

- **seat empty — NOT-RUN:** `seat.spec.ts` does not exercise an empty seat or panel state (a root
  seat's chain-root state or a seat with no delegation); the unknown-id case is the 404 not-found
  state, not empty.
- **seat error — NOT-RUN:** `seat.spec.ts` has no forced 5xx problem-panel test; the unknown-id
  case is a 404 not-found state.

## The view-preset assertion (T20-U5.14)

`apps/walk/e2e/portfolio-organisation/seat.spec.ts` —
`entering a seat changes the view preset only, never a privilege` (passed, 1.8 s). It reads the
view-preset state on `/organisation/chart` (`data-view-preset="org-chart"`), navigates through the
chart's seat link to `/organisation/positions/:id`, and observes the preset become
`seat:<position-id>` while `/api/me` (principal, active tenant, memberships, super-admin flag),
the role-filtered `/api/actions` manifest action set and `authority.list` for the seat are
identical before and after (`toEqual`). GEMBA-WALK-SPEC §3: a role is a view preset, not a
privilege.
