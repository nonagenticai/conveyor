# Deployed browser receipt — the production login is the tested login

`@verify=P1.1` · run 2026-12-04 17:52 CET (16:52Z) · target `https://conveyor.nonagentic.ai`

| Field | Value |
|---|---|
| Subject | deployed image `ghcr.io/nonagenticai/conveyor:latest@sha256:209df48ee30cdcef0771ef81f2cae2a689ea3ded868cc1af4539ce66a8838aa7`, 2/2 ready |
| Mode | real OIDC (auth-code + PKCE) as `conveyor-e2e`; `DEV_AUTH_TOKEN` unset |
| Command | `DEV_AUTH_TOKEN= BASE_URL=https://conveyor.nonagentic.ai E2E_USER=conveyor-e2e E2E_PASS=*** E2E_TOKEN_FILE=/tmp/oidc-token-1466.txt PLAYWRIGHT_CHANNEL=chrome npx playwright test deployed-smoke.spec.ts deployed-refusal.spec.ts --reporter=list --output=/tmp/pw1466-out` |
| Result | **3 passed** (40.3 s): `oidc.setup` 17.5 s, `deployed-refusal` 12.5 s, `deployed-smoke` 8.9 s |

## What the run proves

- **The PKCE login authenticates against the real realm.** `oidc.setup.ts` completes the
  auth-code round trip as `conveyor-e2e`, captures the app's memory-only bearer from its own
  `/api/**` request, and writes the session state.
- **The required deployed workflow passes.** `deployed-smoke.spec.ts`: the console lands on
  Today, the in-SPA rail reads Board, Runs and Search, `.problem` is absent and no response is
  5xx.
- **A role refusal and a tenant refusal fail closed** (`deployed-refusal.spec.ts`, both reads, no
  mutation):
  - `GET /api/platform/tenants` → `403` (the e2e principal holds no `platform_admin`);
  - `GET /api/me` with `x-active-tenant: 00000000-0000-0000-0000-000000000000` → `403` with
    `type: active_tenant_not_permitted` (a selector is matched only against the caller's own
    memberships);
  - after both, the signed-in shell still renders Today.

## Scope and method

- The rest of `apps/web/e2e/` is the **development** suite: its specs create or expect seeded
  fixtures (`dev-a`/`dev-b`) and are not the deployed required set. The deployed run is the two
  required specs above; the dev suite runs in `web.yml` under the dev cookie.
- The config's setup project reads `test-results/oidc-state.json`, so a clean tree dies before
  login; the receipt's run pre-creates an empty state file and points `E2E_TOKEN_FILE` at
  `/tmp` (the 2026-11-16 trap, unchanged).
- The credential is the Keycloak `conveyor-e2e` account; it is read at run time from the
  `keycloak-conveyor-e2e` secret and never committed. The token TTL is 300 s; the run uses it
  immediately after capture.
