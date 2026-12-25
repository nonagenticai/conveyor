# Principal presence — the design contract (GEMBA-WALK)

Status: proposed design record, 2026-12-25 (conveyor#3680). Owner decision pending on the two
items in §9. This record fixes the contract the shared player view needs; no server, schema,
action or game implementation lands from this unit. The adjacent run-presence record,
[GEMBA-WALK-PRESENCE.md](GEMBA-WALK-PRESENCE.md), is **unchanged** by this contract (§1).

Basis: `docs/design/GEMBA-WALK-SPEC.md` §2 (players and roles), §5 (presence gate), §9 (security)
and §10 (operational contract); the gap row `Player presence and shared view` in
[bevy-game-reference-gaps.md](../plans/inception/GEMBA-WALK/bevy-game-reference-gaps.md).

## 1. Scope and the boundary with run presence

The walk is multi-player: several principals of the tenant work the same building and the same
server truth (`GEMBA-WALK-SPEC.md` §2). Today the server exposes **run** presence only, and the
spec's §5 presence bullet says the absence of a player feed is an explicit gate, never a fabricated
crowd.

Run presence (conveyor#1259, [GEMBA-WALK-PRESENCE.md](GEMBA-WALK-PRESENCE.md)) is **left
unchanged**:

- `presence.list` (`crates/actions/src/control/presence.rs`, scopes `runs:read`, tenancy
  `tenant`) returns one item per live run as a computed read over the `run` row and the driving
  `job` lease — never a stored heartbeat.
- Its stream is the tenant-wide topic `presence:<tenant>`, with the `presence.changed` pointer
  `{run_id, status, working}` emitted in the run's own transaction and gated in
  `crates/api/src/routes/events.rs::topic_scope` under `runs:read`.
- Nothing in this record changes `presence.list`, the `presence.changed` payload, the
  `presence:<tenant>` topic, its scope mapping or the run-presence record.

**Principal presence** is a different subject: which authenticated principals are in the
building, on which floor and where, so other players' avatars and the per-floor roster can be
drawn. It has its own state, its own read and its own stream topic; it is never mixed into the
run projection.

## 2. Decision (a) — Identity: the authenticated principal and tenant only

- The key of every principal-presence entry is `(tenant_id, principal_id)`, taken from the
  authenticated `Session` (`crates/auth/src/principal.rs`: `Session.principal.user_id` and
  `Session.tenant`, the latter resolved from membership and the `X-Active-Tenant` header).
  Identity is **never** read from a request field: no client-supplied principal id, display name,
  email, role or seat is accepted, and unknown fields are refused `422 invalid`.
- The display label is server-derived from the principal's own record
  (`Principal.display_name`) and is rendered as text. The assumed role is a view preset, not a
  privilege (`GEMBA-WALK-SPEC.md` §3); a role label, if carried at all, is validated against the
  tenant's role catalogue and is presentation only — it never grants authority and is never a
  free-text string.
- An unauthenticated request is refused `401` by the existing auth layer and no principal is
  listed for it. A machine credential (a licence bearer or `channel` session, `Session.channel`
  `Some`) is not a person in the building and is excluded from principal presence; its work is
  already visible through run presence and the run stream.
- One principal with several tabs or devices is **one** entry: every update upserts the row
  keyed by `(tenant_id, principal_id)` (last write wins), so one person never draws as two
  avatars.

## 3. Decision (b) — Position payload: floor and coarse room or bounded coordinates, no free text

The position payload is a fixed small object with **no free text**:

| Field | Rule |
|---|---|
| `floor` | an integer level index in the building's nine authored levels, `0..=8` (`crates/walk-game/data/building.json` `levels`). Out of range is refused `422 invalid`. |
| `room_id` | optional; an id from the authored room catalogue (`building.json` `rooms`, 72 rooms such as `ceo`, `bmc`, `op9`) when the avatar is in a room, `null` in a corridor, stair or lift. An id not in the catalogue is refused `422 invalid`, never stored. |
| `x`, `z` | bounded floor-plane coordinates clamped to the level's floor bounds, quantised to a coarse grid (0.5 m) before storage and before the event is published. Non-finite or out-of-range numbers are refused `422 invalid`. |
| `heading` | optional, a bounded angle in degrees quantised to 5°, never text. |

Every other field is refused: the payload has no message, status line, URL, emoji, or custom
label field. The stored row and the published event carry only these fields plus the
server-derived identity and timestamps. The payload size is bounded (a fixed schema, at most a
few hundred bytes) so the channel cannot be used to smuggle conversation or programme state. A
position that has not changed is not republished and is stored at the same coarse resolution, so
the contract never records a finer trail than the shared view needs.

## 4. Decision (c) — Update path: a dedicated tenant-scoped action, never a fabricated heartbeat

**Recommendation (default): a dedicated tenant-scoped action set**, `people.update` (enter and
move; the server upserts the caller's own row) and `people.leave` (explicit leave; the server
removes the caller's own row), plus the read `people.list` (the tenant's live entries) —
`kind = internal`, `tenancy = tenant`, effect `write` for update/leave and `read` for the list,
with idempotency keys on update/leave. Each action derives identity and tenant from the session,
validates the payload in §3, and bounds the update rate per principal (at most one accepted update
per 5 s; excess updates are coalesced to the latest or refused `429`, never queued without
bound).

The alternative — a derived read from existing session traffic — is rejected as the default
because a session or API request proves only that a request happened: it carries no floor or
room, so a derived read would still need a client-selected location on some endpoint, and
attaching location to every unrelated request would leak building position into telemetry. The
owner may still choose that option in §9; until adopted, none is built.

A **fabricated client heartbeat is refused**: a client cannot author a presence row, a roster
entry or another principal's position. Presence is server truth — the result of an authenticated
action whose identity, tenant, bounds, rate and expiry are all enforced by the server. A failed
or refused update changes nothing and publishes no event. The game client does not keep a local
roster that outlives the server's answer: every list is `people.list`, and every event is the
server's.

## 5. Decision (d) — Leave and expiry: an explicit leave event plus a bounded TTL

- **Leave.** `people.leave` removes the caller's row and appends the `people.left` pointer. The
  client calls it when the player closes the tab, signs out or navigates away from the building
  (a `fetch` with `keepalive` on `pagehide`/`visibilitychange`, because `EventSource` cannot
  carry the bearer and a normal fetch may be cancelled on unload). A leave for a principal with
  no live row is a no-op success.
- **Expiry.** Every update sets `expires_at = now() + ttl` on the server with a server-fixed TTL
  (default 60 s, read from tenant config, never client-set). The read filters
  `expires_at > now()`, so an expired entry can never appear in the roster or the stream, even if
  a prune is late; the client also drops an entry whose last `updated_at` is older than the TTL
  it read from the list answer. A crashed tab, a lost network or a killed browser therefore
  cannot leave a ghost entry: the row expires within one TTL, and the absence of a fresh update
  is the server-side proof, not a client promise.
- The game client sends a bounded refresh only while the game is visible and signed in (at most
  once per TTL/3), so the write rate is bounded by the contract; a hidden tab stops refreshing
  and its entry expires honestly.
- The table holds one row per principal and no history: leave deletes the row and expiry makes
  it invisible, so principal presence is ephemeral location state, not a movement log.

## 6. Decision (e) — Isolation: tenant scoping by RLS; another tenant sees none of the events

- The state lives in one tenant-scoped table (`principal_presence`), created by a migration that
  follows the estate pattern (`migrations/0003_action_registry.sql`,
  `migrations/0289_produce_qc_result.sql`): `tenant_id uuid NOT NULL DEFAULT app_current_tenant()`,
  `ENABLE ROW LEVEL SECURITY`, `FORCE ROW LEVEL SECURITY`, and a `tenant_isolation` policy
  `USING (tenant_id = app_current_tenant()) WITH CHECK (tenant_id = app_current_tenant())`. The
  runtime role never bypasses it.
- Every store read and write runs through `begin_scoped(pool, tenant)` and carries `tenant_id`
  in its predicate as well as in the RLS policy (defence in depth).
- The stream is tenant-scoped end to end: the subscriber's tenant comes from the authenticated
  session, the outbox row carries `tenant_id`, the SSE replay is `outbox::replay_scoped(pool,
  tenant, …)` and the live doorbell re-runs the same scoped query
  (`crates/api/src/routes/events.rs`). A topic naming another tenant's id is resolved only
  inside the caller's own tenant: a different tenant subscribing to `people:<other-tenant>` sees
  none of those events, and the same is true of `people.list` and of every write.
- A tenant that revokes the presence read scope gets scope-denied refusals and no frames
  (`ensure_topics_permitted`).

## 7. Decision (f) — The stream topic and events on the existing SSE surface

- **Topic (recommended default): `people:<tenant-id>`**, a distinct tenant-wide topic on the
  existing `GET /api/events?topics=…` surface, so run presence keeps its meaning and its
  `presence:<tenant>` topic is untouched. The topic name fits the surface's
  `<aggregate>:<uuid>` grammar (`outbox::valid_topic`), and `topic_scope("people")` maps to the
  principal-presence read scope (recommended: a `people:read` scope granted to every role by
  default and revocable per tenant, the same shape as the open read scopes `kata` and
  `conversation` in `events.rs`).
- **Events:** `people.entered` (first live row for a principal), `people.moved` (floor, room or
  coarse position changed), and `people.left` (explicit leave) — CONTRACT §7 `<aggregate>.verb`
  names, each carrying the thin pointer `{principal_id, display_name, role_label?, floor,
  room_id, x, z, heading?, expires_at}` with `aggregate_type = "people"` and
  `aggregate_id = principal_id`. Events are appended to the outbox in the same transaction as
  the row change, so the read and the stream cannot disagree.
- The surface's existing mechanics apply unchanged: `Last-Event-ID` = `event.seq`, bounded replay
  followed by the live doorbell, `resync` on a replay-window overflow or slow client,
  `stream.live` at the live boundary, and the bearer carried by `fetch` + `ReadableStream` (never
  `EventSource`). A client that missed frames re-reads `people.list` and continues from the
  stream. Expiry publishes no event (the TTL bound is the removal); clients expire by TTL.
- Run presence keeps `presence:<tenant>` and `presence.changed` exactly as they are today; the
  two topics are independent subscriptions.

## 8. Decision (g) — The game client contract: remote avatars and the per-floor roster

- **Gating.** The client subscribes to `people:<tenant>` and calls `people.list`/`people.update`
  only when the read action is in the manifest and the stream subscription is permitted. When
  it is absent the walk renders its own avatar and the mirrored agents and shows the shared view
  as an explicit gate (`GEMBA-WALK-SPEC.md` §5) — never a fabricated crowd.
- **Update.** On entering the building, on a floor or room change, and at the bounded refresh
  interval while visible, the client sends its authenticated `floor`, `room_id`, coarse bounded
  `x`/`z` and optional `heading`. It holds the token in memory only and sends the bearer plus
  `X-Active-Tenant`, exactly like every other action.
- **Remote avatars.** One remote avatar per `principal_id`, never per tab; the player's own
  principal is excluded from the list and never drawn twice. The display name is the server's
  string rendered as text (never HTML); the assumed-role label is presentation only and never an
  authority. An avatar on another floor is not drawn in the current floor's world but is listed
  in that floor's roster. An entry that leaves is removed at the `people.left` event; an entry
  whose TTL passed without an update is removed by the client's TTL expiry; no ghost marker is
  ever drawn. The stream is cancelled on navigation and re-established with `Last-Event-ID` (or
  by re-reading the list).
- **Per-floor roster.** A roster view lists `people.list` entries on the viewed floor (and the
  count per floor), sorted stably by display name and principal id; it shows only the fields the
  contract carries (name, role label, floor, room) and never invents a member. An empty list is
  shown as empty, not as the local player.
- **Privacy.** Principal presence shows only what this contract carries; no email, no free text,
  no history. Signing out or closing the game leaves the building immediately where the browser
  allows, and the TTL bounds the rest.

## 9. Owner decisions (pending — a session does not sign as owner)

| # | Decision | Recommendation (default until the owner decides) | Status |
|---|---|---|---|
| 1 | Update path: a dedicated tenant-scoped action, a derived read from existing session traffic, or no presence | the dedicated action set `people.update` / `people.leave` / `people.list` with the bounded TTL and the refused fabricated heartbeat in §4 | pending owner |
| 2 | Stream topic: a new `people:<tenant>` topic or an extension of `presence:<tenant>` | the distinct `people:<tenant>` topic with `people.entered` / `people.moved` / `people.left`, leaving run presence untouched | pending owner |

**Implementation gate.** No server table, action, scope, topic, client avatar or roster is built
until the owner adopts this record (or changes the two decisions above and re-states the
contract). The follow-on units are a server unit (migration, actions, outbox events, topic scope)
and a game unit (the remote avatars and the per-floor roster), each scheduled from this record.
