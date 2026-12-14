# The walk suite, locally

`scripts/walk-local.sh` runs the walk's Playwright suite against a real conveyor server,
Postgres 18 and Redis on loopback, then feeds the suite's JSON report to the P6 coverage
instrument. It exists so a spec or world change gets its first verdict in about 1.4 minutes
instead of after a full CI cycle. The values are copied from the walk CI job
(`.github/workflows/walk.yml`): same images, ports, roles file, app env and instrument
command.

The estate forbids local Rust compilation (owner direction 2026-11-20), so the script never
runs `cargo` or `wasm-bindgen`. It runs the published server image (`WALK_IMAGE` when set,
else `ghcr.io/nonagenticai/conveyor:latest`) and downloads the published wasm bundle
(`walk_world.js` + `walk_world_bg.wasm`) from `https://game.nonagentic.ai/pkg/` into the
gitignored `apps/walk/pkg/`. CI builds both from source, so a local green proves the specs
against the published server and wasm — not against an unmerged server change.

**Name the build you tested.** `up` prints the image reference and its digest. `latest` can
lag the pod, so a green against a stale image certifies code that is not the code of record;
pin the tag to the deployed build when that matters:

```
$ WALK_IMAGE=ghcr.io/nonagenticai/conveyor:sha-<main short> scripts/walk-local.sh up
...
image: ghcr.io/nonagenticai/conveyor:sha-abc1234
digest: ghcr.io/nonagenticai/conveyor@sha256:...
```

The digest the deployment actually runs is its pod's `imageID`; the release check compares the
two, never a remembered tag.

## Prerequisites

- Docker running.
- Nothing else: `test` installs `apps/walk` dependencies with `npm ci` when `node_modules` is
  missing (a fresh worktree has none).
- A browser the config can launch. The config defaults to channel `chrome`; CI installs
  Chromium and sets `PLAYWRIGHT_CHANNEL=chromium`. Either have Chrome installed, or run
  `npx playwright install chromium` and export `PLAYWRIGHT_CHANNEL=chromium`.

## Commands

### `up`

Starts the containers (Postgres, Redis, the server and its worker), creates `conveyor_e2e` and
its two roles if absent, runs `migrate --dev-seed`, waits for `/health/ready` (which requires a
fresh worker heartbeat, #2607) and fetches the wasm. It leaves the stack running.

```
$ scripts/walk-local.sh up
started conveyor-walk-local-pg
started conveyor-walk-local-redis
postgres ready on 127.0.0.1:55432
redis ready on 127.0.0.1:56379
created database conveyor_e2e
roles loaded from scripts/db-roles.sql
<the migrate output>
migrate --dev-seed complete
started conveyor-walk-local-app
started conveyor-walk-local-worker
READY http://127.0.0.1:8930/health/ready
fetching https://game.nonagentic.ai/pkg/walk_world.js
fetching https://game.nonagentic.ai/pkg/walk_world_bg.wasm
```

Run again, it reuses what is there: `container conveyor-walk-local-pg already running`,
`database conveyor_e2e already exists`, `have apps/walk/pkg/walk_world.js`.

### `test [playwright args...]`

Runs `npx playwright test` in `apps/walk` with `DEV_AUTH_TOKEN=dev:alice`, then the P6
instrument from the repo root. A red suite stops before the instrument and exits non-zero; so
does the instrument.

The report is deleted first, so the instrument can only ever certify **this** run, and a run
that writes no report (a `--list`, or a custom `--reporter`) fails rather than passing on a
stale file.

Extra arguments are forwarded for a single spec — `scripts/walk-local.sh test
e2e/wings/board.spec.ts` — but a filtered run **skips** the instrument and says so: the parity
gate is `--require-verified`, and it fails every registered row whose spec did not run, so a
filtered run could only ever print a red that means nothing. Use no arguments for the full
gate.

```
$ scripts/walk-local.sh test
Running 241 tests using 1 worker
...
  241 passed (1.5m)
walk coverage: routes 56 (absent 0, registered 56, verified 56); actions 638 (...); gaps 0
```

Playwright's config starts `apps/walk/dev-server.mjs` on 8932 as the local origin and
proxies `/api`, `/config.json` and `/health` same-origin to the server on 8930, forcing
`Host: game.nonagentic.ai`. Leave `BASE_URL` unset locally: setting it disables that web
server and points the suite at an external origin instead.

### `down`

Removes exactly the `conveyor-walk-local-*` containers. It never touches another container
and never prunes.

```
$ scripts/walk-local.sh down
removed conveyor-walk-local-pg
removed conveyor-walk-local-redis
removed conveyor-walk-local-app
removed conveyor-walk-local-worker
```

Running it again prints `no container conveyor-walk-local-pg` and so on.

### `status`

```
$ scripts/walk-local.sh status
ports: postgres 55432, redis 56379, server 8930 (loopback only)
conveyor-walk-local-pg           running
conveyor-walk-local-redis        running
conveyor-walk-local-app          running
conveyor-walk-local-worker       running
health: http://127.0.0.1:8930/health/ready ready
```

## Two traps that make a green suite insufficient

1. **`client.invoke` posts `{input: …}`.** The browser client (`apps/walk/src/api/client.js`)
   POSTs `/api/actions/{name}/invocations` with the payload wrapped as `{"input": {...}}`.
   A spec or curl that posts the fields at the top level gets a 422; wrap them under
   `input`.
2. **A control whose action the role lacks never renders.** `GET /api/actions` is the
   role-filtered manifest, and the world draws controls only from it. Under
   `DEV_AUTH_TOKEN=dev:alice`, a control for an action her role does not hold is absent from
   the DOM, so a locator failure can mean "not granted", not "broken". A spec that needs such
   an action must intercept `**/api/actions` with `page.route(...)` and add the action to the
   returned `actions` array before navigating.

## Measured baseline

`241 passed` in about 1.5 minutes on `main@036b101f9` against the deployed image digest, with
the instrument reading 56 routes / 638 actions / 0 gaps. The test count follows the head (a
wing's specs add or remove cases); the route and action counts are the census's, and those are
the ones to treat as fixed.

## Ports and safety

Loopback only: Postgres 55432, Redis 56379, server 8930. Port 6380 belongs to another
repository's stack and is never used. If a container this script did not start publishes one
of the three ports, `up` names it and exits non-zero rather than fighting it. Every
subcommand is safe to run twice.
