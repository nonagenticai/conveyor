# conveyor

[![CI](https://github.com/nonagenticai/conveyor/actions/workflows/ci-public.yml/badge.svg)](https://github.com/nonagenticai/conveyor/actions/workflows/ci-public.yml)
[![Release](https://img.shields.io/github/v/release/nonagenticai/conveyor)](https://github.com/nonagenticai/conveyor/releases)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

The new conveyor: one Rust application (workspace in `crates/` and `apps/`), Postgres 19, Leptos
web UI.

- Design and roadmap: <https://conveyor.nonagentic.ai/design/>
- Studio (public progress record): <https://conveyor.nonagentic.ai/design/studio.html>
- Programme progress (live-record dossier, 2026-12-16): [`docs/plans/PROGRAMME-PROGRESS.md`](docs/plans/PROGRAMME-PROGRESS.md)
- Programme definition: [`docs/plans/P0-programme-definition.md`](docs/plans/P0-programme-definition.md)
- Product spec: `docs/SPEC.md`
- Plan index and slice statuses: `docs/plans/00-INDEX.md`
- Delivery protocol: `docs/plans/03-DELIVERY.md`
- Remaining-work audit: `docs/evidence/2026-11-10-plan-audit.md`
- Decisions: `docs/decisions/`

New here? [`CONTRIBUTING.md`](CONTRIBUTING.md) starts with five-minute paths that do not need Rust,
and merged contributions are credited in [`CONTRIBUTORS.md`](CONTRIBUTORS.md) unless the contributor
opts out.

Behaviour changes start from a maintainer-triaged GitHub unit issue. The queue is
`gh issue list --label unit --state open`. New work is a project = one PR (ADR 0044, amended
2026-12-31): `project/<KEY>` into its tranche, listing its work packages. Each package has an anchor issue
`work-package` + `wp:<uuid>` and lands on the project branch without a PR of its own; finished tranches go
into `main`. In-flight pre-2026-12-27 lanes keep the legacy one issue = one branch `issue/<n>-<slug>` =
one PR. A
change that does not alter behaviour — a typo, a broken link, a docs clarification — can go straight
to a pull request; see [`CONTRIBUTING.md`](CONTRIBUTING.md).

Contributing: [`CONTRIBUTING.md`](CONTRIBUTING.md) · Security: [`SECURITY.md`](SECURITY.md) ·
Conduct: [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md) · Licence: Apache-2.0 ([`LICENSE`](LICENSE)).

## Security

Report vulnerabilities privately through the repository's Security tab — see
[`SECURITY.md`](SECURITY.md). Do not open a public issue for a security problem.

## Contributing

Issues and pull requests are welcome. [`CONTRIBUTING.md`](CONTRIBUTING.md) lists the five-minute
first steps, the local gate, DCO sign-off, the small-fix path and how maintainers accept a
contribution; [`CONTRIBUTORS.md`](CONTRIBUTORS.md) records merged contributions.

## Operating conveyor

### Build and capability discovery

`GET /health`, `GET /health/live`, `GET /health/ready` and `GET /version` require no token.
`GET /version` answers from the process's own `Config` and compiled action registry, with no
database read: it returns `git_sha`, `build_time` and every registered action's `name`, `version`
and `kind` (in registry/name order).

```json
{
  "git_sha": "abc123def456",
  "build_time": "2026-12-15T08:12:00Z",
  "actions": [
    {"name": "produce.speech", "version": 1, "kind": "external"}
  ]
}
```

`git_sha` and `build_time` are `null` when the image was not stamped with `CONVEYOR_GIT_SHA` /
`CONVEYOR_BUILD_TIME`; no default is invented. `/version` reports identity and versions only —
read an input schema from the action's OpenAPI operation or the authenticated manifest
`GET /api/actions`.

### Tokens, app licence and destination credentials

Every action invocation and the action manifest require `Authorization: Bearer <token>`.

- **Bearer token.** A licence token (non-JWT) for the tenant, or with `CONVEYOR_DEV_AUTH=1` the
  development bearer `dev:<login>`. A bearer holding more than one tenant membership selects the
  active tenant with `X-Active-Tenant`.
- **App-level licence.** The tenant must hold an active `app_licence` row for `APP_KEY` (default
  `conveyor`). The scheduled `licence.sync` job writes that row from
  `GET /licenses/active?tenant_id=<id>&app_key=<APP_KEY>` when `LICENCES_BASE_URL` is set; request
  paths never call the licences service. Read the synced row with the `licences.get` action:

  ```sh
  curl -sS -X POST "$BASE/api/actions/licences.get/invocations" \
    -H "Authorization: Bearer $TOKEN" -H "Content-Type: application/json" \
    -d '{"input": {}}'
  ```

  A request without the entitlement is `403 licence_required`; a stale or missing row is refreshed
  by `licence.sync`.
- **Destination credentials.** `produce.speech` and `media.transcribe` call licence-gated media
  hosts that resolve the tenant from the tenant's sealed `licence.token`. Seal it (write-only;
  there is no reveal action) with `secrets.create` and rotate it with `secrets.rotate`:

  ```sh
  curl -sS -X POST "$BASE/api/actions/secrets.create/invocations" \
    -H "Authorization: Bearer $TOKEN" -H "Content-Type: application/json" \
    -d '{"input":{"name":"licence.token","value":"<licence-token>"}}'
  ```

  The token must be minted for the destination's licence app: `speech` for `produce.speech`
  (service key `tts`) and `transcription` for `media.transcribe` (service key `asr`). A licence
  refusal is `403 action-licence-refused` and names the required app key (for example
  ``needs licence app `speech` ``); an unsealed tenant is `503 action-service-unconfigured`
  naming `licence.token`.
- **Media destinations.** The host base URL is the tenant's `service_endpoint.set` row for
  `tts` / `asr`, else `CONVEYOR_EXTERNAL_TTS_URL` / `CONVEYOR_EXTERNAL_ASR_URL`. Neither has a
  default; an unconfigured destination is a typed `503`.

### HTTP invocation path

Every registered action is `POST /api/actions/<name>/invocations` with the body
`{"input": { ... }}` (plus `"approval_id"` when the action is gated). The request may carry
`Idempotency-Key` for replay-safe writes. Success returns the action's status and the envelope
`{"output": ..., "request_id": ..., "duration_ms": ...}`; a refusal is RFC 9457
`application/problem+json` with the action's typed code. Add `Prefer: respond-async` to receive
`202` with `{"invocation_id": ...}` and a `Location` header for `GET /api/invocations/<id>`.
An unknown action name answers `404 action-not-found`.

A non-internal action, e.g. the read-only `media.capabilities`:

```sh
curl -sS -X POST "$BASE/api/actions/media.capabilities/invocations" \
  -H "Authorization: Bearer $TOKEN" -H "Content-Type: application/json" \
  -d '{"input": {}}'
```

### Composing a walkthrough or demo film through a workflow

`produce.walkthrough` and `produce.demo_film` are detached handlers reachable only with internal
authority: a direct HTTP or MCP call is refused `403 internal_action`. The operator path is a
published workflow whose `action` node dispatches the composer, triggered with
`workflow_runs.start`.

When `produce.walkthrough`'s `login` declares a one-time-code challenge, its `input_template`
needs the `gate` parent the approval hangs on (as in the example below): pass exactly one of
`gate.project_id` or `gate.card_id`. An OTP login without `gate` is refused (`gate`/`missing`),
and a `gate` on a login with no OTP challenge is refused too. `produce.demo_film` has no `gate`
or login member of its own; its input is closed over `chapters` (or a stored
`timeline_document`), `deck` and `output`.

Create the draft workflow, publish it, then start a run:

```sh
# 1. create the draft (returns its id and version ETag)
curl -sS -X POST "$BASE/api/actions/workflows.create/invocations" \
  -H "Authorization: Bearer $TOKEN" -H "Content-Type: application/json" \
  -d '{
    "input": {
      "key": "demo.walkthrough",
      "title": "Demo walkthrough",
      "definition": {
        "schema": 1,
        "nodes": [{
          "id": "walkthrough",
          "kind": "action",
          "action": "produce.walkthrough",
          "input_template": {
            "url": "{{ run.inputs.url }}",
            "gate": {"project_id": "{{ run.inputs.project_id }}"},
            "login": "{{ run.inputs.login }}",
            "record": {"duration_ms": 12000, "width": 1920, "height": 1080, "fps": 30}
          }
        }],
        "edges": []
      }
    }
  }'

# 2. publish that version with workflows.publish (pass If-Match with its version ETag)

# 3. trigger the published workflow
curl -sS -X POST "$BASE/api/actions/workflow_runs.start/invocations" \
  -H "Authorization: Bearer $TOKEN" -H "Content-Type: application/json" \
  -d '{
    "input": {
      "workflow_id": "<published-workflow-id>",
      "project_id": "<project-uuid>",
      "inputs": {
        "project_id": "<project-uuid>",
        "url": "https://example.test/page",
        "login": {
          "url": "https://example.test/login",
          "username": "operator",
          "password": "<password>",
          "username_selector": "#email",
          "password_selector": "#password",
          "submit_selector": "#submit",
          "otp": {
            "otp_selector": "#code",
            "submit_selector": "#verify",
            "wait_ms": 60000
          }
        }
      }
    }
  }'
```

For a composed film, use the same workflow shape with `"action": "produce.demo_film"` and an
`input_template` carrying the `chapters`, `deck` and `output` document. `produce.demo_film`'s
input is closed (`DemoFilmIn` accepts only `chapters`, `deck` and `output`); `gate` is the
surrounding workflow / `produce.walkthrough` OTP path's member and is not accepted by this
action:

```json
{
  "id": "film",
  "kind": "action",
  "action": "produce.demo_film",
  "input_template": {
    "chapters": [
      {
        "kind": "slide",
        "source": "Intro",
        "seconds": 4,
        "narration": {"text": "Welcome", "language": "en-US"}
      },
      {
        "kind": "clip",
        "source": "{{ run.inputs.clip_document }}",
        "seconds": 30
      },
      {
        "kind": "slide",
        "source": "Outro",
        "seconds": 5,
        "narration": {"text": "Thanks for watching", "language": "en-US"}
      }
    ],
    "deck": {
      "title": "Demo",
      "slides": [
        {"layout": "title", "title": "Intro"},
        {"layout": "bullets", "title": "Outro", "bullets": ["Thanks for watching"]}
      ]
    },
    "output": {"width": 1920, "height": 1080, "fps": 30}
  }
}
```

A slide chapter's `source` names a slide in `deck.slides` by exact title or 0-based index, so a
deck carrying at least one slide is required whenever a slide chapter is used (`image` slides are
emitted in the standalone deck only and cannot be film chapters). A `clip` (or `still`) chapter's
`source` is a stored document id; a clip document must be `video/mp4`, `video/quicktime` or
`video/webm`. `output.codec` (`h264`) and `output.crf` (`18`) are fixed encoder-contract
defaults and may be omitted. The exact chapter fields (`source`, `seconds`, `narration`,
`captions`, `marks`, `trim`, `animation`, `transition`) are in the action's input schema
(OpenAPI operation or authenticated manifest). The `project_id` at the top level of the
`workflow_runs.start` input is the run's project parent and is separate from any
`gate.project_id` an OTP-bearing `produce.walkthrough` node uses.

## Request limits

A refusal is an RFC 9457 problem document, with two exceptions. An MCP message with too many values
gets `400` with a JSON-RPC error. A channel update that cannot be read is acknowledged with `200`,
so that its platform does not send it again.

The web app sends nothing again by itself. The media runner does, for up to two minutes: it repeats
the report of an output or a result after `403`, `408`, `5xx` or a lost connection.

| Answer | When | What to do |
|---|---|---|
| `413` | The body is over the limit of its route, or a file is over the cap of its type; the text names the limit. A declared `Content-Length` over the limit is refused before the body is read | Send less |
| `503` with `Retry-After` | There is no room for the request now (`overloaded`), or no place to check a large input for this tenant (`validation_busy`) | Send the same request again after that time |
| `408` | The body stopped arriving, or arrives too slowly | Send the request again |
| `422` | A JSON body holds too many values, is nested too deeply, or needs more memory than one request may take | Send less |

A caller whose credential is checked gets the `503` before the body is read, when the declared length
needs more than 1 MiB of memory and that is not free. Other requests get it while the body arrives.
The rest of a body that gets `413`, or `503` or `422` for want of memory, is thrown away for up to
10 seconds, or until the client is silent for 2 seconds, so that a client that is still sending gets
the answer. One that sends for longer can find the connection closed, and so can one whose progress
report of a job is too long.

An ordinary JSON body may have 16 MiB and an MCP message 4 MiB. One `documents.create` call carries
a new file of at most 10 MiB, or 120 MiB for a video or ZIP file; `CONVEYOR_DOCUMENT_CREATE_MAX_MIB`
sets the second number. Documents that already exist stay readable and downloadable whatever their
size.

## Runtime configuration

Every runtime variable the service reads is listed here with its purpose, default and whether it
is required. `crates/api/src/config.rs` (with `conveyor_auth::AuthConfig`), the sealed-credential
store and the worker bus are the source; the acceptance check `scripts/ci/tests/repository_scope.sh
REPOSP3.1` fails when a code variable is missing here or a row is incomplete.

| Variable | Purpose | Default | Required |
|---|---|---|---|
| `APP_ENV` | Runtime environment; development/dev/test/local enable dev auth | development | no |
| `APP_KEY` | Application key the licence entitlement is looked up for | conveyor | no |
| `BIND_ADDR` | Listen address of the HTTP server | 0.0.0.0:8930 | no |
| `BILLING_BASE_URL` | Billing service base URL for cost and usage reads | — | no |
| `BUNDLE_MINTER_CLIENT_ID` | Secure-apps client id for the platform bundle minter | — | no |
| `BUNDLE_MINTER_CLIENT_SECRET` | Secure-apps client secret for the platform bundle minter | — | no |
| `CONVEYOR_ADMIN_DOOR_AZP` | Comma-separated client ids accepted at the portal-admin service door | — (door closed 503) | no |
| `CONVEYOR_ADMIN_DOOR_ISSUER` | Comma-separated issuer pin(s) for the portal-admin service token | — (door closed 503) | no |
| `CONVEYOR_ADMIN_DOOR_ROLE` | Realm role the portal-admin service token must hold | — (door closed 503) | no |
| `CONVEYOR_ADMIN_USER_ISSUER` | Comma-separated issuer pin(s) for the forwarded portal administrator JWT | — (door closed 503) | no |
| `CONVEYOR_ADMIN_USER_ROLES` | Comma-separated portal realm roles accepted for the forwarded human | platform-admin, super_admin | no |
| `CONVEYOR_APPROVER_OIDC_CLIENT_ID` | Optional machine approver client id accepted as azp | — | no |
| `CONVEYOR_BUILD_TIME` | RFC 3339 image build time reported by /version | — | no |
| `CONVEYOR_DEPLOYED_DIGEST` | Serving image digest injected by the deployment | — | no |
| `CONVEYOR_DESIGN_PACK_ROOT` | Git-synced design-pack root read before the image site root | — (image root) | no |
| `CONVEYOR_DEV_AUTH` | Development bearer auth dev:<login>; refused outside development APP_ENV | false | no |
| `CONVEYOR_DOCUMENT_CREATE_MAX_MIB` | Largest new file one documents.create call may carry, in whole MiB; a value that does not fit in the memory of one tenant is refused at startup | 120 | no |
| `CONVEYOR_EXTERNAL_ASR_URL` | Transcription host base URL when the tenant has no service_endpoint row | — (transcription refuses 503) | no |
| `CONVEYOR_EXTERNAL_CODING_URL` | Coding service base URL for coding_jobs calls | — (coding calls refuse 503) | no |
| `CONVEYOR_EXTERNAL_TTS_URL` | Speech host base URL when the tenant has no service_endpoint row | — (speech refuses 503) | no |
| `CONVEYOR_GAME_HOSTS` | Comma-separated game host names served the walk tree only | — (game host not configured) | no |
| `CONVEYOR_GAME_OIDC_CLIENT_ID` | Second first-party azp for the Gemba Walk client | — | no |
| `CONVEYOR_GAME_PUBLIC_URL` | Canonical game origin the /walk 308 redirect targets | derived from CONVEYOR_GAME_HOSTS | no |
| `CONVEYOR_GITHUB_API_BASE` | GitHub API base URL for repository issue and CI reads | https://api.github.com | no |
| `CONVEYOR_GIT_SHA` | Commit SHA the image was built from reported by /version | — | no |
| `CONVEYOR_INTERNAL_INFERENCE_ROUTER_URL` | Operator-configured in-cluster inference-router base URL (plain http, validated at boot) | — | no |
| `CONVEYOR_JOB_TOKEN_KEY` | 32-byte HMAC key for runner job tokens; unset is fail-closed | — (fail-closed) | no |
| `CONVEYOR_OIDC_AUDIENCE` | Default OIDC audience and client id | conveyor | no |
| `CONVEYOR_OIDC_CLIENT_ID` | OIDC client id accepted as azp | CONVEYOR_OIDC_AUDIENCE | no |
| `CONVEYOR_OIDC_ISSUER` | OIDC issuer URL for identity verification | — | yes |
| `CONVEYOR_OIDC_JWKS_URL` | OIDC JWKS endpoint overriding the issuer default | <issuer>/protocol/openid-connect/certs | no |
| `CONVEYOR_PUBLIC_REPOSITORY` | Repository slug the public design site's live issue registry binds when the public tenant has several repositories | — (ambiguous binding refuses 503) | no |
| `CONVEYOR_PUBLIC_TENANT` | Tenant slug whose published rows the public design site serves | — (live window closed) | no |
| `CONVEYOR_RUNNER_BASE_URL` | In-cluster base URL a dispatched runner pod calls back on | — (dispatch fail-closed) | no |
| `CONVEYOR_RUNNER_IMAGES` | kind=image map for runner dispatch; absent kinds have no image | — (empty) | no |
| `CONVEYOR_SECRET_KEK` | Base64 32-byte KEK sealing tenant secrets and repository credentials | — | yes |
| `CONVEYOR_SESSION_CLIENT_ID` | Secure-apps client id for the session channel | — | no |
| `CONVEYOR_SESSION_CLIENT_SECRET` | Secure-apps client secret for the session channel | — | no |
| `CONVEYOR_SIGNUP_APPROVER_IDS` | Telegram user ids allowed to decide early-access signup | — | no |
| `CONVEYOR_SIGNUP_DECIDER_AZP` | azp expected at the Telegram signup decision door | chat-bridge-signup-decider-fr | no |
| `CONVEYOR_SIGNUP_DECIDER_ISSUER` | Issuer expected at the Telegram signup decision door | derived from KEYCLOAK_ADMIN_URL | no |
| `CONVEYOR_SIGNUP_DECIDER_ROLE` | Realm role required at the Telegram signup decision door | fr-signup-decide | no |
| `CONVEYOR_SIGNUP_ENABLED` | Master switch for the early-access signup routes | false | no |
| `CONVEYOR_SIGNUP_INTAKE_AZP` | azp expected at the signup intake door | fr-signup-intake | no |
| `CONVEYOR_SIGNUP_INTAKE_ISSUER` | Issuer expected at the signup intake door | derived from KEYCLOAK_ADMIN_URL | no |
| `CONVEYOR_SIGNUP_INTAKE_ROLE` | Realm role required at the signup intake door | fr-signup-intake | no |
| `CONVEYOR_SIGNUP_PUBLIC_URL` | Origin of the Open in conveyor signup deep link | — | no |
| `CONVEYOR_SIGNUP_QUEUE_MAX_PENDING` | Pending signup rows past which intake refuses | 500 | no |
| `CONVEYOR_SIGNUP_TELEGRAM_API_URL` | Telegram Bot API base for signup notifications | https://api.telegram.org | no |
| `CONVEYOR_SIGNUP_TELEGRAM_BOT_TOKEN` | Telegram bot token for signup notifications | — | no |
| `CONVEYOR_SIGNUP_TELEGRAM_CHAT_ID` | Telegram chat id for signup notifications | — | no |
| `CONVEYOR_SIGNUP_TELEGRAM_THREAD_ID` | Telegram forum topic id for signup notifications | — | no |
| `CONVEYOR_WALK_HOSTS` | Comma-separated cluster-reachable walk origin host(s) serving the walk SPA and /config.json | — (walk origin off) | no |
| `CONVEYOR_WEB_ROOT` | Site root the committed design pack is read from | — (embedded pack) | no |
| `DATABASE_LISTEN_URL` | Runtime direct Postgres URL for SSE LISTEN and doorbells | postgres://conveyor_runtime:conveyor_runtime_dev@127.0.0.1:5439/conveyor_dev | no |
| `DATABASE_MIGRATE_URL` | Migration owner direct Postgres URL | postgres://conveyor_migrate:conveyor_migrate_dev@127.0.0.1:5439/conveyor_dev | no |
| `DATABASE_URL` | Runtime Postgres URL through pgbouncer transaction pooling | postgres://conveyor_runtime:conveyor_runtime_dev@127.0.0.1:6439/conveyor_dev | no |
| `GITHUB_READ_TOKEN` | Optional read-only GitHub token for non-tenant GitHub reads; not used for issue or CI tenant reads | — | no |
| `JOB_LEASE_SECS` | Runner job lease seconds (minimum 1) | 60 | no |
| `KEYCLOAK_ADMIN_CLIENT_ID` | Keycloak admin client id for the conveyor realm | — | no |
| `KEYCLOAK_ADMIN_CLIENT_SECRET` | Keycloak admin client secret for the conveyor realm | — | no |
| `KEYCLOAK_ADMIN_REALM` | Keycloak realm for admin operations | — | no |
| `KEYCLOAK_ADMIN_URL` | Public Keycloak base URL for the conveyor realm | — | no |
| `LICENCES_BASE_URL` | Licences service base URL for licence.sync; unset disables sync | — (sync disabled) | no |
| `PROVISIONING_BASE_URL` | Platform provisioning service base URL | — | no |
| `REDIS_URL` | Event bus Redis URL; unset runs Postgres-only with the job arm driving | — (bus consumer off) | no |
| `SERVICE_CLIENT_ID` | Secure-apps S2S client id for token minting | — | no |
| `SERVICE_CLIENT_SECRET` | Secure-apps S2S client secret for token minting | — | no |
| `SERVICE_TOKEN_URL` | Secure-apps S2S token endpoint | — | no |
| `TELEGRAM_GEORGE_USER_ID` | Legacy alias for CONVEYOR_SIGNUP_APPROVER_IDS | — | no |

Repository issue reads (`GET /api/issues`) and `ops.git_ci_status` resolve the caller tenant's
registered repository (`repository` row plus the sealed `secret` named by its
`credential_secret_id`, the credential alias) — they never fall back to a platform repository
or the retired `CONVEYOR_CI_TOKEN`. A tenant with no registered repository or no usable sealed
credential gets the named `issue-registry-unconfigured` / `ci-unconfigured` refusal.

### Development compose stack

`compose.yaml` renders every variable `app` and `worker` read from the documented contract. Its
dev-only values are not production secrets: `POSTGRES_PASSWORD`/`conveyor_*_dev` are the local
roles from `scripts/db-roles.sql`, and `CONVEYOR_SECRET_KEK` is a base64 32-byte dev sealing
key that exists only so repository and CI sealed credentials can be exercised locally.

- **GitHub endpoint (disabled in dev):** `GITHUB_READ_TOKEN` is unset and no tenant repository
  credential is seeded; `/api/issues` refuses `issue-registry-unconfigured` and `ops.git_ci_status`
  refuses `ci-unconfigured`. Point `CONVEYOR_GITHUB_API_BASE` at a local stub when exercising
  the repository binding locally.
- **Coding endpoint (disabled in dev):** `CONVEYOR_EXTERNAL_CODING_URL` is unset, so coding
  actions answer the typed 503 unconfigured refusal; a local stub URL can be supplied.
- **Licence endpoint (disabled in dev):** `LICENCES_BASE_URL` is unset; `licence.sync` is
  unavailable and every other job runs unaffected.
- **Optional profile substitutions:** `${STRATA_RAG_IMAGE:-...}` and `${MLX_API_KEY:-}` always
  resolve to their compose defaults; no live production credential is required.

## Licensing

The code in this repository is Apache-2.0 and needs no licence key to build, test or run.
`LICENCES_BASE_URL` is **optional**: unset, licence sync is unavailable and every other job
runs unaffected. With it set, sync failures are retried and never written on a guess.

The licensing stack is public too — [`licenses`](https://github.com/nonagenticai/licenses) (entitlements, plans and tokens) and [`license-authz`](https://github.com/nonagenticai/license-authz) (the Envoy `ext_authz` enforcement point). Neither is required to run this code.

## License

Apache-2.0 — see [`LICENSE`](LICENSE) and [`NOTICE`](NOTICE).
