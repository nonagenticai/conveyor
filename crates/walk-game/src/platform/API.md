# The platform bridge API — P5 (F-UI6, issue #1283)

This is the interface `bevy/destinations` (F-UI5) builds on. It is frozen when the
`bevy/platform` part merges into the game branch; a change is a change to this file first,
on its own commit.

**Shape.** The rules are Rust (`crates/walk-game/src/platform/`), the mechanism is the thin
`web/platform.js` module the page installs as `window.__platform`. The Rust side reaches it
through `js_sys`; every call crosses the boundary as a JSON string (never a structured clone),
and every async call resolves `{ok, value}` or `{ok, error}` — a rejection would lose its
message across the wasm-bindgen boundary.

**The session is memory-only for the access token.** The access token is a field of the
runtime and is never written to sessionStorage, localStorage or the URL. The PKCE verifier and
state do go to sessionStorage for the round trip (they are not credentials), and the one-time
code is stripped from the address bar before the exchange.

**#4430 additions to the session.** The refresh token is session-scoped in sessionStorage under
`conveyor.walk.oidc.refresh` (cleared on sign-out and on a refused renewal), and the chosen
workspace id is session-scoped under `conveyor.walk.tenant`. A page reload exchanges the stored
refresh token before `/api/me` is read, so the tab resumes without re-authenticating in the
issuer. An authenticated call that answers 401 runs ONE refresh exchange for every concurrent
caller (single-flight), retries once with the renewed bearer and the same `X-Active-Tenant`,
and a refused renewal or a second 401 ends the session cleanly on `signed-out` with the readable
notice `Your session expired — sign in again.` — token, refresh, tenant, identity and manifest
are cleared and no tenant-scoped poller is left running.

## `window.__walkGame.platform()` — the read-only surface

Contract version `PLATFORM_API_VERSION = 1` (`platform/bridge.rs`).

| field | meaning |
|---|---|
| `version` | `1` |
| `status` | `booting \| signed-out \| tenant-required \| signed-in \| no-workspace \| error` (`no-workspace`: an authenticated principal with zero memberships; the panel offers Sign out and makes no tenant-scoped call) |
| `authMode` | `dev \| oidc \| none`, from `/config.json` |
| `tokenInMemory` | whether the runtime holds an access token — never the token itself |
| `principal` | `{displayName, subject}` or null |
| `tenant` | `{id, slug}` or null |
| `memberships` | **#1546 addition.** `{id, slug, name, role}` rows from `/api/me`; the tenant chooser draws these |
| `manifestCount` | the role-filtered manifest's entry count |
| `listed` / `decisions` | the read model (`decisions.list`): `{id, title, version}` rows |
| `selected` | the record the `If-Match` write will edit, or null |
| `route` | `{hash, level, room}` — the fragment the URL names |
| `sse` | `{topic, frames, last, lastId, open}` — the live stream's counters |
| `problem` | `{status, kind, text}` — the last server refusal, verbatim |
| `error` | the session notice (e.g. the expired-session sentence) or null |
| `writes` | writes issued through the bridge |

## The runtime functions (`platform/runtime.rs`)

| call | effect |
|---|---|
| `boot()` | `/config.json` → the PKCE callback if one is present → reload resume: exchange the stored refresh token (`conveyor.walk.oidc.refresh`) if present → read the stored workspace (`conveyor.walk.tenant`) → `/api/me` (carrying that workspace) → **a tenant must be named** → `/api/actions` → `decisions.list`. A stale or forged stored workspace (403 `active_tenant_not_permitted` / 400 `active_tenant_invalid`) is removed and `/api/me` is re-read without the header so the picker appears; a 400 `active_tenant_required` stops at `tenant-required`; zero memberships stops at `no-workspace` with no manifest read or tenant-scoped request (the server answers 400 `active_tenant_required` for several memberships; measured #1546) |
| `sign_in()` | dev: `POST /__dev/login` then reload; OIDC: verifier + S256 challenge → the issuer's authorize URL |
| `sign_out()` | **#4430 addition.** Clears the in-memory session and the sessionStorage keys first (refresh, tenant, PKCE), then ends the credential: dev mode `POST /__dev/logout` then reload `/`; OIDC the issuer's `/protocol/openid-connect/logout` with `client_id` and this origin's `/` as `post_logout_redirect_uri`; otherwise `/` |
| `create_decision()` | `decisions.create` with the manifest's `Idempotency-Key` rule, then refetch and subscribe |
| `edit_decision()` | `decisions.update` with `If-Match` at the read model's version, then refetch |
| `choose_tenant(id)` | **#1546 addition, #4430 switcher.** Names one of the caller's own memberships (an id outside the rows is ignored), persists it (`conveyor.walk.tenant`), clears the manifest/read model/selection/stream, sets `X-Active-Tenant`, drops the previous workspace's record ids from the route, then loads the manifest and the read model. The signed-in panel offers the switcher only when there is more than one membership (`platform.tenant.<slug>`) |
| `refresh_decisions()` | `decisions.list` |
| `invoke_action(name, input, if_match, approval_id)` | **P6 addition.** Any manifest action: `POST /api/actions/{name}/invocations` with the session headers, a fresh `Idempotency-Key` when the manifest's rule asks, `If-Match` when a version is held, and `approval_id` in the body when the action is destructive. Returns the response's `output`; a refusal is the mapped `problem`, verbatim. A write (the manifest's `effect`) repeated while the identical one is in flight is sent once and both callers get its answer; reads are never merged |
| `describe(name)` | **P6 addition.** `actions.describe {name}` → `{input, output, effect, tenancy, confirm, …}`, the schema-form source |
| `get_json(path)` | **P6 addition.** A literal `GET` read where the app contract has one (`/api/boards/<id>`, `/api/projects`), same headers, same verbatim refusal |
| `download_artefact(path, name)` | **#1824 addition.** One job artefact through the authenticated host `download`: the session headers (never a bare `<a href>`), the browser saves the blob, and a refusal (404, 503) is the mapped `problem`, verbatim |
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
- `platform::pkce` — the authorize URL, the redirect URI, the code-exchange body and, from
  #4430, the refresh-grant body and the issuer's end-session (logout) URL.
- `platform::session_flow` — **#4430 addition.** The session lifecycle rules: the storage keys
  (`conveyor.walk.oidc.refresh`, `conveyor.walk.tenant`), the token-response parse, the
  refresh outcome classification (`Renewed | Refused | Unavailable`), the reload-resume rule
  (`should_resume`), the stale-workspace and `active_tenant_required` checks, and the tenant
  state rule (`Ready | TenantRequired | NoWorkspace`: zero memberships is the honest
  no-workspace state).
- `platform::tenant` — **#1546 addition.** The `/api/me` membership parse, the automatic
  single-membership pick, and the must-choose rule (several memberships, no active tenant).
- `platform::session` — the header set: `accept` always; `authorization` while a token is held;
  `x-active-tenant` when a tenant is named; `if-match` and `idempotency-key` only when held.

## The SSE bridge protocol (`web/platform.js`)

`sse(spec, onMessage)` delivers `{"chunk": "…"}` for bytes and `{"error": "…", "status": <http
status | 0>}` for a failed or ended stream. **#4430:** a non-2xx answer reports its HTTP status
so the Rust side can treat a 401 as the single-flight refresh (one reconnect with the renewed
bearer and the same `last-event-id` cursor) rather than a generic drop. A stream that keeps
refusing its fresh bearer before its first chunk, or a refused refresh, ends the session
cleanly; once the reopened stream delivers a chunk it is live again and the next expiry renews
once more. The caller's `spec.headers` are merged over the
stream's `accept: text/event-stream` default, so `authorization`, `x-active-tenant` and
`last-event-id` travel on the reconnect.

## The screens (#4430)

- The signed-in platform panel (`platform/panel.rs`) offers Sign out (`platform.signout`) in
  every authenticated state, and the workspace switcher (`platform.tenant.<slug>`) only when
  the principal has more than one membership. `no-workspace` renders "No workspace membership"
  with Sign out and no tenant-scoped control; `tenant-required` renders one picker button per
  membership row.
- A destination screen renders the `no-workspace` gate (`dest.gate.no-workspace`) with Sign out
  and reads nothing tenant-scoped unless the session is `signed-in` with a tenant.

## What the destinations part may and may not do

May: call `runtime::invoke(..)` for any manifest action, `runtime::subscribe(..)`, read
`window.__walkGame.platform()`, and push its own routes through `Route`.

May not: write the token anywhere, replace the manifest rule with its own, bypass
`platform::problem`'s mapping (the server's refusal is shown verbatim), or add a second
`/api/events` parser.
