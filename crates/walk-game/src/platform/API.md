# The platform bridge API — P5 (F-UI6, issue #1283)

This is the interface `bevy/destinations` (F-UI5) builds on. It is frozen when the
`bevy/platform` part merges into the game branch; a change is a change to this file first,
on its own commit.

**Shape.** The rules are Rust (`crates/walk-game/src/platform/`), the mechanism is the thin
`web/platform.js` module the page installs as `window.__platform`. The Rust side reaches it
through `js_sys`; every call crosses the boundary as a JSON string (never a structured clone),
and every async call resolves `{ok, value}` or `{ok, error}` — a rejection would lose its
message across the wasm-bindgen boundary.

**The session is memory-only.** The access token is a field of the runtime and is never
written to sessionStorage, localStorage or the URL. The PKCE verifier and state do go to
sessionStorage for the round trip (they are not credentials), and the one-time code is
stripped from the address bar before the exchange.

## `window.__walkGame.platform()` — the read-only surface

Contract version `PLATFORM_API_VERSION = 1` (`platform/bridge.rs`).

| field | meaning |
|---|---|
| `version` | `1` |
| `status` | `booting \| signed-out \| signed-in \| error` |
| `authMode` | `dev \| oidc \| none`, from `/config.json` |
| `tokenInMemory` | whether the runtime holds an access token — never the token itself |
| `principal` | `{displayName, subject}` or null |
| `tenant` | `{id, slug}` or null |
| `manifestCount` | the role-filtered manifest's entry count |
| `listed` / `decisions` | the read model (`decisions.list`): `{id, title, version}` rows |
| `selected` | the record the `If-Match` write will edit, or null |
| `route` | `{hash, level, room}` — the fragment the URL names |
| `sse` | `{topic, frames, last, lastId, open}` — the live stream's counters |
| `problem` | `{status, kind, text}` — the last server refusal, verbatim |
| `writes` | writes issued through the bridge |

## The runtime functions (`platform/runtime.rs`)

| call | effect |
|---|---|
| `boot()` | `/config.json` → the PKCE callback if one is present → `/api/me` → `/api/actions` → `decisions.list` |
| `sign_in()` | dev: `POST /__dev/login` then reload; OIDC: verifier + S256 challenge → the issuer's authorize URL |
| `create_decision()` | `decisions.create` with the manifest's `Idempotency-Key` rule, then refetch and subscribe |
| `edit_decision()` | `decisions.update` with `If-Match` at the read model's version, then refetch |
| `refresh_decisions()` | `decisions.list` |
| `invoke_action(name, input, if_match, approval_id)` | **P6 addition.** Any manifest action: `POST /api/actions/{name}/invocations` with the session headers, a fresh `Idempotency-Key` when the manifest's rule asks, `If-Match` when a version is held, and `approval_id` in the body when the action is destructive. Returns the response's `output`; a refusal is the mapped `problem`, verbatim |
| `describe(name)` | **P6 addition.** `actions.describe {name}` → `{input, output, effect, tenancy, confirm, …}`, the schema-form source |
| `get_json(path)` | **P6 addition.** A literal `GET` read where the app contract has one (`/api/boards/<id>`, `/api/projects`), same headers, same verbatim refusal |
| `subscribe(id)` | `GET /api/events?topics=governed_asset:<id>`; frames are parsed by `platform::sse` |
| `subscribe_topic(topic)` | **P6 addition.** The same stream for any topic (`run`, `board:<id>`, …); one stream at a time, a new call replaces the old |
| `take_pop()` / `route_now()` / `write_route(..)` | the history contract the plugin drives |

## The rules (native, `cargo test -p walk-game`)

- `platform::manifest` — the `/api/actions` parse and the idempotency rule (a manifest entry
  that is not declared idempotent gets a key; an action absent from the manifest gets none).
- `platform::problem` — RFC 9457 mapping: `type — detail — request <id>`, then `field: detail`
  per `errors[]` entry. A non-problem body keeps the status and never becomes the refusal text.
- `platform::sse` — the frame parser (LF/CRLF/CR, comments, keepalives, `data:` joining,
  incomplete tails). `stream.live` never moves the resume cursor.
- `platform::route` — `#/floor/<level>` and `#/floor/<level>/room/<id>`; unknown segments are
  skipped, a room without a floor is not a state.
- `platform::pkce` — the authorize URL, the redirect URI and the exchange body.
- `platform::session` — the header set: `accept` always; `authorization` while a token is held;
  `x-active-tenant` when a tenant is named; `if-match` and `idempotency-key` only when held.

## What the destinations part may and may not do

May: call `runtime::invoke(..)` for any manifest action, `runtime::subscribe(..)`, read
`window.__walkGame.platform()`, and push its own routes through `Route`.

May not: write the token anywhere, replace the manifest rule with its own, bypass
`platform::problem`'s mapping (the server's refusal is shown verbatim), or add a second
`/api/events` parser.
