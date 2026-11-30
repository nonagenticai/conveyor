# GEMBA-WALK — The real sign-in proof

Measured 2026-11-30 on `https://game.nonagentic.ai/` at the claim head `98f6bea15` (base
`origin/main` `9928d9e5`). The proof is a real `conveyor-e2e` sign-in through the `conveyor-game`
public client, not a redirect. The password was read at the act from the documented cluster secret
into a 0600 file; neither the password nor the access token appears in this record.

## The host and its client

`GET https://game.nonagentic.ai/config.json` → 200:

```json
{"client_id":"conveyor-game","dev_auth":false,"issuer":"https://auth.nonagentic.ai/realms/conveyor"}
```

The unauthenticated gate is real: `GET https://game.nonagentic.ai/api/me` → **401**.

## Discovery and JWKS

`GET https://auth.nonagentic.ai/realms/conveyor/.well-known/openid-configuration` → 200:

| Field | Value |
|---|---|
| issuer | `https://auth.nonagentic.ai/realms/conveyor` |
| authorization_endpoint | `https://auth.nonagentic.ai/realms/conveyor/protocol/openid-connect/auth` |
| token_endpoint | `https://auth.nonagentic.ai/realms/conveyor/protocol/openid-connect/token` |
| jwks_uri | `https://auth.nonagentic.ai/realms/conveyor/protocol/openid-connect/certs` |

`GET <jwks_uri>` → 200.

## The authorization request

The browser's authorization request carried:

| Parameter | Value |
|---|---|
| `client_id` | `conveyor-game` |
| `redirect_uri` | `https://game.nonagentic.ai/` |
| `response_type` | `code` |
| `scope` | `openid email profile` |
| `code_challenge_method` | `S256` |

## The token claims

The memory-only access token on the first authenticated `/api` request carried:

| Claim | Value |
|---|---|
| `azp` | `conveyor-game` |
| `aud` | `conveyor` |
| `iss` | `https://auth.nonagentic.ai/realms/conveyor` |
| `preferred_username` | `conveyor-e2e` |

The token was read from the browser's memory, decoded for these public claims, and never stored.
The `azp` is the game client and the audience is `conveyor`; the API's allowlist accepts exactly
`{conveyor-web, conveyor-game}` against that audience.

## The API flow

| Request | Status |
|---|---|
| `/api/me` before sign-in | 401 |
| `/api/me` after sign-in | 200 |
| `/api/actions` | 200 |
| `/api/actions/programmes.list/invocations` (the Portfolio read) | 200 |

## The commands

```bash
# the deployed setup and the game spec, as conveyor-e2e
cd apps/walk
BASE_URL=https://game.nonagentic.ai E2E_USER=conveyor-e2e \
  E2E_PASS="$(cat ~/.conveyor/conveyor-e2e.pass)" PLAYWRIGHT_CHANNEL=chromium \
  npx playwright test e2e/deployed/oidc.setup.ts e2e/deployed/game.spec.ts
```

Result: **2 passed (12.4s)** — the setup signed in through Keycloak and the game spec read the
Portfolio with `/api/me` 200 and no 5xx.

A second run with a temporary capture instrument (not committed) recorded the authorization
parameters and the token claims above; it passed 2/2 in 8.4s and wrote the claims only.

A non-browser direct-grant probe was attempted first and was refused at the edge with HTTP 403
(Cloudflare error 1010); the token endpoint does not accept that client path. The browser round
trip above is the proof.

## The failure path

If the sign-in fails, the failure is classified (redirect, client, token) and fixed as a gitops
correction under CR-WALK-001/ADR 0024: the realm patch, the tunnel ingress or the VirtualService is
changed, deployed and read back, and this proof is re-run. A second realm or a second user set is
never the remedy (ADR 0024 §5); a redirect that merely reaches Keycloak is not acceptance.

## Links

- Issue: #1085 (this unit); #817 (the close, U12)
- ADR: `docs/decisions/0024-gemba-walk-host-and-identity.md`
- Change request: `docs/plans/inception/GEMBA-WALK/08-change-request-001-host-and-identity.md`
- Spec: `docs/design/GEMBA-WALK-SPEC.md` §11
- Specs: `apps/walk/e2e/deployed/oidc.setup.ts`, `apps/walk/e2e/deployed/game.spec.ts`
