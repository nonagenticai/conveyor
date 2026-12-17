# conveyor

[![CI](https://github.com/nonagenticai/conveyor/actions/workflows/ci-public.yml/badge.svg)](https://github.com/nonagenticai/conveyor/actions/workflows/ci-public.yml)
[![Release](https://img.shields.io/github/v/release/nonagenticai/conveyor)](https://github.com/nonagenticai/conveyor/releases)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

The new conveyor: one Rust application (workspace in `crates/` and `apps/`), Postgres 19, Leptos
web UI.

- Design and roadmap: <https://conveyor.nonagentic.ai/design/>
- Studio (public progress record): <https://conveyor.nonagentic.ai/design/studio.html>
- Programme progress (live-record dossier, 2026-12-16): [`docs/plans/PROGRAMME-PROGRESS.md`](docs/plans/PROGRAMME-PROGRESS.md) — rendered as `/design/docs/plans/PROGRAMME-PROGRESS.html`
- Programme definition: [`docs/plans/P0-programme-definition.md`](docs/plans/P0-programme-definition.md) — rendered as `/design/docs/plans/P0-programme-definition.html`
- Product spec: `docs/SPEC.md`
- Plan index and slice statuses: `docs/plans/00-INDEX.md`
- Delivery protocol: `docs/plans/03-DELIVERY.md`
- Remaining-work audit: `docs/evidence/2026-11-10-plan-audit.md`
- Decisions: `docs/decisions/`

New here? [`CONTRIBUTING.md`](CONTRIBUTING.md) starts with five-minute paths that do not need Rust,
and merged contributions are credited in [`CONTRIBUTORS.md`](CONTRIBUTORS.md) unless the contributor
opts out.

Behaviour changes start from a maintainer-triaged GitHub unit issue. The queue is
`gh issue list --label unit --state open`; one issue = one branch `issue/<n>-<slug>` = one PR. A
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

## Licensing

The code in this repository is Apache-2.0 and needs no licence key to build, test or run.
`LICENCES_BASE_URL` is **optional**: unset, licence sync is unavailable and every other job
runs unaffected. With it set, sync failures are retried and never written on a guess.

The licensing stack is public too — [`licenses`](https://github.com/nonagenticai/licenses) (entitlements, plans and tokens) and [`license-authz`](https://github.com/nonagenticai/license-authz) (the Envoy `ext_authz` enforcement point). Neither is required to run this code.

## License

Apache-2.0 — see [`LICENSE`](LICENSE) and [`NOTICE`](NOTICE).
