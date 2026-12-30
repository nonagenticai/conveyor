# 01 — CONTRACT

**Authority:** this file is the single source of cross-slice rules. Slice plans may add detail but may not
redefine anything here. A slice that needs a different rule returns a `CONTRACT-CHANGE REQUEST` in its plan;
only the main session may amend this file.

Sources: `docs/SPEC.md` §3 (decisions D1–D20), §5, §6, §7. Written 2026-11-07, before any slice plan.

---

## 1. Workspace

```
crates/domain     pure aggregates, state machines, invariants — no IO, no sqlx, no axum
crates/store      queries + migrations + outbox — the ONLY crate that speaks SQL
crates/api        axum routers, utoipa, problem+json
crates/actions    ActionSpec, registry, invocation, MCP projection, external OpenAPI ingest
crates/actions-derive  the `#[action]` proc macro; `[lib] proc-macro = true`; depended on only by `crates/actions`,
                  which re-exports it. Added 2026-11-07 on S04's CONTRACT-CHANGE REQUEST: a proc macro cannot live
                  in a normal crate, and the derive is what makes the four artifacts share one field set.
crates/auth       OIDC/JWKS, TenantId, licence extractor, RLS context
crates/render     pure model → SVG / PNG / PDF / XMI / markdown
crates/bus        the care-bus port: envelope, Redis Streams, consumer groups, dead letter (S13)
crates/workflow   RETAINED (owner ruling 2026-11-09): the workflow engine — the tool-sequence executor a
                  process `call` step falls back to. Never a top-level executor
apps/server       composition root: serve | migrate | worker | admin
apps/web          the Rust UI (stack decided by S1)
```

Modules, not crates: `jobs`, `realtime`, `search`, `integrations` (live inside the crate that owns them).
The workspace is **11 members** (nine from the SPEC + `actions-derive` + `crates/bus`). **Amended 2026-11-09,
corrected as built 2026-11-10:** `crates/bus` is added and the count is **11**, not 10. The earlier claim that
`crates/workflow` "retires and the count stays 10" is superseded — **owner ruling 2026-11-09: the workflow engine
is retained** as the **tool-sequence executor** (`crates/workflow`, the `workflow` table,
`workflows.*`/`workflow_runs.*` and the `workflow.node`/`workflow.start` job kinds stay). A process `call` step
resolves `child_process_key` **process-first, workflow-second**. The process is still the top-level executor — an
ordered list of steps (see §21) — and the retained engine is never a second one.
Every crate: `#![forbid(unsafe_code)]`, edition 2024, toolchain from `rust-toolchain.toml` (1.99.0).

**Dependency direction is enforced by the compiler:** `api → actions → store → domain`; `domain` depends on
nothing internal; `render` depends on `domain` only. `store` never depends on `api` or `actions`.
**Amended 2026-11-08 (S08 Part B2):** `api → render` and `actions → render`. Both terminate at `render → domain`,
so the graph stays acyclic and `render` stays a leaf — this file never said who may consume `render`, and the
renderer is useless if only a crate that may not exist yet can call it. `render` still never depends on `store`,
`actions` or `api`.

## 2. Schema and migrations

- Migrations live at `migrations/`, embedded with `sqlx::migrate!`. Forward only, never edited after the slice
  that ships them closes, no down migrations.
- **Ownership:** S2 ships `0001_platform.sql`; S3 ships `0002_domain.sql`; **every later slice ships its own
  migration** (`NNNN_<slice>_<desc>.sql`). S3 must not pre-create a later slice's tables.
- `tenant_id uuid NOT NULL` on every tenant-owned table; `ENABLE` **and `FORCE` ROW LEVEL SECURITY** + policy
  `tenant_isolation` using `current_setting('app.current_tenant', true)::uuid` (FORCE is not optional — without it
  the owner reads everything, and S03's gate counts 14 `FORCE` lines).
- Runtime role `conveyor_runtime NOSUPERUSER NOBYPASSRLS`; migration role separate, owns the schema.
- ⛔ **FORCE RLS makes every text-search index unusable unless its operator is LEAKPROOF, and none of them
  ship that way.** Measured 2026-11-08 on `postgres:18`: `ts_match_vq` (`tsvector @@ tsquery`),
  `texticlike` (`ILIKE`), `pg_trgm`'s `similarity_op` (`%`) and `word_similarity_op` (`<%`) all have
  `proleakproof = false`, and the planner will not use an index on a non-leakproof qual while a policy
  applies. `search.query` silently degraded to a per-tenant btree scan and a row filter; marking
  `ts_match_vq` and `word_similarity_op` leakproof turned the same statement into a `BitmapOr` over
  `governed_asset_tsv_idx` and `…_title_trgm_idx` (1.6 ms over 50 000 rows). The `ALTER FUNCTION` needs a
  superuser, so it lives in **`scripts/db-roles.sql`** — the file whose contract is "run me as superuser
  before migrating" — which now creates `pg_trgm`, marks both, and raises if either is still not leakproof.
  Any future slice that indexes text under RLS inherits this; do not re-derive it, and never "fix" it by
  relaxing FORCE.
- Naming: lowercase singular tables (`card`, not `cards`); `app_user` not `user`; `position` not `order`;
  `timestamptz` everywhere, UTC.
- **The eleven S02-owned tables** (data-arch §2.1 identity/tenancy + §2.2 platform): `tenant`, `app_user`,
  `membership`, `department`, `event`, `job`, `schedule`, `audit_event`, `action_invocation`,
  `idempotency_key`, `app_licence`. S3 owns none of them; SPEC §6's "platform tables" names the seven in §2.2,
  which is not this list (2026-11-07: `department` was missing here while S02 shipped it).
- Every tenant-owned table carries `created_at`; mutable aggregates also carry `updated_at` and `version bigint`. Append-only/immutable facts (`revision`, `trace_link`, `approval_decision`) carry `created_at` only — S3-D5 says a decision is a fact.
- **A single-column FK does not enforce tenancy.** Referential-integrity checks bypass RLS, so a `tenant_id=A` row can name tenant B's parent id and the FK accepts it (measured on S03's schema, 2026-11-08). Every store function that takes a parent id resolves that id **inside the caller's tenant scope in the same transaction** and fails on a miss — never rely on the FK. A composite `(tenant_id, parent_id)` FK would be a data-arch change, not a slice decision.

## 3. Identity and concurrency

- Primary keys are uuid v7. **No external id is ever a primary key** (no `planka_card_id`).
- Every mutable aggregate has `version bigint NOT NULL DEFAULT 1`.
- **Edits** (PATCH/PUT/DELETE and action invocations that replace an existing representation — `*.update`,
  `cards.move`, `cards.archive`, `*.delete`, `cards.claim`) require `If-Match: "<version>"`; a mismatch is
  `412 Precondition Failed` with the current representation in the problem body. No blind writes.
- **State transitions are status-guarded, not version-guarded.** An action that flips a documented state by
  matching the expected status in its `WHERE` — `approvals.decide`, `procedures.publish`, `workflows.publish`,
  `runs.start`/`.finish`/`.cancel`, `procedure_runs.*`, `andon.engage`/`.release` — takes **no** `If-Match` and no
  `version` input; a zero-row update because the state moved is `409` with the current state in the problem body.
  The reason is not convenience: `andon_state` is a per-tenant singleton with no read action to learn a version
  from, and an approval is decided by a quorum count, not by replacing the row.
- Creation returns `201` + `ETag`.
- **A run is a tree (added 2026-11-09).** `run.parent_run_id`, `run.step_id` and `run.depth` (`0 ≤ depth ≤ 3`).
  One live **root** run per card — `uq_run_live` is partial on `parent_run_id IS NULL` (and `uq_run_project_live`
  likewise) — and one live child per `(parent_run_id, step_id)`, with one row per attempt. A live parent may start
  child runs for a capability call or the coach; cancel cascades from parent to children; a child's failure does not
  re-fire the parent's `err.card`. The old card-wide index is dropped by `0035_process_tree.sql`.

## 4. The list is the state

- `list.kind ∈ {intake, active, waiting, done, archive}`. A card's lifecycle is `list_id` + `archived_at`.
  **There is no `card.state` column.**
- Card-type × list legality is a domain-invariant function (`domain::board::may_move`), never a DB trigger and
  never a per-flow rule.
- A claim is one conditional `UPDATE` on the card row (assignee + `lease_expires_at` + `version`), not a second
  lease store.

## 5. API

- `/api/<resource>`, unversioned. Never `/api/v1/...`.
- Errors: RFC 9457 `application/problem+json` with `type` (stable slug), `title`, `status`, `detail`,
  `instance`, `request_id`, and `errors[]` for validation. No ad-hoc error envelopes.
- `X-Request-Id` is accepted or minted, echoed on every response, and recorded in `audit_event`.
- Pagination: opaque cursor (`?cursor=&limit=`), default 50, max 200. The encoding is private to
  each action (base64 of `(sort_key, id)`, or — as `prompt_audits.list`/`prompt_findings.list`
  do with `(created_at, uuid)` and `prompt_recipes.list` with `(key, version)` — a JSON tuple)
  and must never be documented as stable.
- POST accepts `Idempotency-Key`, scoped `(tenant_id, action_or_route, key)`, 24 h TTL; replay returns the
  original status and body.
- Health: `/health`, `/health/live`, `/health/ready`. `/health/ready` checks Postgres, the
  approved action-registry surface and the worker heartbeat; a 200 reports the `database`,
  `action_registry` and `worker` components `ok`, while a failure (including an absent or stale
  worker heartbeat) answers 503 with a ProblemDetail naming the dependency or worker.
  Tenant schedulability is a separate read, `GET /api/platform/tenants/{id}/readiness` — whether
  one tenant owns its default schedules, published process catalogue and active prompts. A
  tenant's content gap is reported there and never changes `/health/ready`'s status (#2692).

## 6. Actions

- Name grammar: `<resource>.<verb>`, resource plural, verb imperative (`cards.move`, `projects.create`,
  `approvals.decide`). The integer `version` is part of the spec, not the name.
- **Three shared input envelopes**, so no slice has to redefine them: `IdIn = {id}`, `PageIn = {cursor?, limit?}`
  (default 50, max 200 — §5), `Page<T> = {items: T[], next_cursor?}`. A slice names them; it never re-specifies
  their fields.
- One declaration produces: the manifest entry, the OpenAPI operation, the MCP tool, and the invocation route.
  MCP tool name = action name with `.` → `_` (`cards_move`).
- `GET /api/actions` → manifest. `POST /api/actions/{name}/invocations` → `{input}` → `{output}`.
- **An action's output is JSON, so an artefact travels inside it.** A rendered or exported document is carried
  as `content_b64` (binary: SVG/PNG/PDF) or as the text itself (XMI), always with `media_type`,
  `content_sha256` and `byte_len`, and always capped — over the cap is a `422`, never a truncated document.
  A `GET` route that returns raw bytes is **not** an action: it exists because a browser `<img>`/download cannot
  POST and cannot send a bearer header, it shares the same pure function so the two can never disagree, and it
  has no MCP projection. (Established by S08's `models.render`/`export_xmi`; S09's documents inherit it.)
- Every invocation writes `action_invocation` (actor, action, input hash, outcome, duration, trace id) **and**
  an `audit_event` in the same transaction as its mutation.
- `kind: internal | external`. External actions are ingested from a service `openapi.json`; timeout
  and circuit breaker are per-action fields; a schema refresh that removes or retypes a field needs explicit
  approval before it is applied.
- Default timeout 30 s; actions declare `idempotent: bool`.
- **`If-Match` on an internal invocation.** Over HTTP it is the header (§3). A process (procedure) step —
  which invokes the same action internally — carries the identical value as the reserved input member `_version`; the
  executor strips it before schema validation and passes it as the precondition. A template resolves it at step
  time (`"{{card.version}}"`, inside the step transaction), so it is the version read in that transaction, and a
  concurrent change is a `412` to the step — never a blind write and never a second body field on the action.

## 7. Events and jobs

- Outbox row written in the same transaction as the mutation:

```
event(seq bigserial pk, id uuid not null default uuidv7(), tenant_id uuid not null,
      topic text not null, type text not null, aggregate_type text not null, aggregate_id uuid not null,
      payload jsonb not null default '{}', correlation_id uuid, causation_id uuid, created_at timestamptz)
```

- `pg_notify('conveyor_event', seq::text)` in the same transaction. SSE consumes `seq` as the event id —
  `Last-Event-ID` replay is `seq > $last ORDER BY seq`, filtered by the subscribed topics.
- Delivery is at-least-once. Consumers must be idempotent on `id`.
- **The live boundary is a control frame.** After the replay loop exits, the stream emits one `stream.live`
  frame carrying `{last_event_id}`; it has no `id` and never moves the client's cursor. It exists so
  "replayed" and "live (doorbell)" are distinguishable without a clock (added 2026-11-29, #1008).
- **Event `type` grammar: `<aggregate>.<past-tense verb>`, exactly one dot** (`card.moved`, `governed_asset.created`,
  `conversation_turn.created`) — the aggregate is the table that owns the emitter, matching §6's one-dot action rule.
- **A read action may emit — one named exception.** `models.render` and `models.export_xmi` emit
  `model.exported` (an export is an auditable act: who took a copy of which model, in which format). Every
  other read emits nothing. This is recorded rather than re-derived because "reads are pure" is a rule a later
  reader will assume; if a second read-emitting action appears, it belongs here, not in a handler comment.
- Topic grammar: `<aggregate>:{uuid}` (`board:…`, `run:…`) or `<aggregate>` for tenant-wide.
- `job(kind, dedupe_key)` is unique per tenant; workers claim with `FOR UPDATE SKIP LOCKED` and a fenced
  `lease_until` + `lease_token`; `schedule` rows materialise jobs under one advisory lock. No `setInterval`.
- **The bus (added 2026-11-09; S13).** The `event` row is the publish source: `event.bus_stream_id text null` and
  `event.published_at timestamptz null` are added by the implementation migration; a relay reads unpublished rows by
  `seq` (woken by `pg_notify`, polling as the fallback), XADDs the envelope
  `{id, topic, from, correlation_id, procedure, tenant_id, job, payload}` to Redis Streams, and records the stream
  id. Consumers use groups `process` and `tool`, `XREADGROUP`/`XACK` after the handler's transaction commits, and
  `XAUTOCLAIM` for entries a dead consumer left pending; after 5 deliveries an entry is XADDed to `bus:dead` with
  its reason and the original envelope. **The bus is a nudge, never the record:** `run`/`run_step`/`event` hold the
  truth, every handler is idempotent on the envelope id and its natural key, and a Redis loss is recovered by
  re-publishing the unacked rows. Topic grammar: `work.requested|succeeded|failed`, `tool.call|response`,
  `dead.letter`. **As built (2026-11-10):** the cursor columns are added by S13's `0035_process_tree.sql`;
  `crates/bus` implements the envelope, the two groups, `XAUTOCLAIM` and `bus:dead` after 5 deliveries; the relay
  reads `event` by `seq` and records `bus_stream_id`/`published_at`; the `process.step` job is the Redis-absent
  fallback (a run still executes from Postgres with Redis down); and CI starts a dind Redis from the archetype's
  `redis_image`. The `workflow.node` and `workflow.start` job kinds are **retained** with the workflow engine
  (owner ruling 2026-11-09, §21) — they are the tool-sequence executor's job kinds, never the process executor's.

## 8. Channels

- One `delivery` row per (message, channel, recipient). State machine:
  `pending → sent → delivered | failed | expired`.
- Channel kinds: `web`, `telegram`, `mcp`. A reply resolves to the same `approval` / `comment` / `cards.move`
  action regardless of channel — there is no per-channel mutation path.
- **One MCP surface (D19).** The app's own `rmcp` server at `/mcp` projects the action registry as tools — S04
  ships the transport, S10 the projection. Consumers differ by **principal**, not by protocol: the `agent` app
  authenticates with a licence bearer and acts as an `app_user(kind='agent')`; other machine consumers use their
  own principal. There is no signed channel and no five-command grammar.
- ✅ **CONTRACT CHANGE ACCEPTED — §8, "two MCP surfaces" → one (2026-11-08).** The 2026-11-07 rule ("the two
  surfaces must never be conflated; a token on `/mcp` is not a substitute for the signed channel") is withdrawn by
  SPEC **D19**. One surface, with the consumer boundary stated by principal. **S06b acts on this rule.** This block
  previously read "S06b may not act on this until the request is accepted"; that condition is discharged by D19, and
  S06a — which the withdrawn rule described — is not built.
- **S06d — one connector standard.** Web, Telegram and MCP are instances of one class; a connector kind
  is a registry entry (typed config + schema, named sealed secrets, default grants, authenticate/parse/send).
  `POST /api/channels/{binding_id}/inbound` is the one inbound path and `crates/actions/src/channel/command.rs`
  is the one text grammar; an adapter never authorizes. A binding's `config` stores non-secret values and
  **secret names**, never values; config and credentials are entered through the web UI and live in Postgres.
- A provisioned connector has one machine identity per `(tenant, kind)`
  (`app_user(kind='service', oidc_subject='service:<kind>:<tenant>')`, membership `kata_executor`). Its
  authorization is the tenant's `channel_action_grant` set for that kind, never the role's scope surface;
  `channels.policy_*` is the tenant-admin's matrix. `approval_decision.decided_by_kind`: a connector decision is
  `decided_by_kind='service'`, MCP is `'agent'`, web is `'human'`; `via` carries the channel and the
  transport sender reference.
- **Multicast and first response.** A pending approval is offered to every eligible channel
  (`interaction_dispatch`, one row per recipient; the PK is the idempotency). The approval's status guard
  arbitrates; `interaction.close` expires every live sibling delivery with `last_error='superseded:
  resolved via <channel>'` and sends one closure notice per dispatch. A question **is** an approval.
- **The machine floor cannot be granted.** `ActionSpec::machine_forbidden` refuses every `evals:approve`
  action, the held-out reads (`eval_results.get`, `eval_runs.export`), `eval_signoffs.request`, the
  administrative resources (`actions, catalogues, channels, departments, invites, jobs, licences,
  members, roles, schedules, secrets, tenants, webhooks`), `boards.set_member` (access control) and
  `workflows.*` authoring to every machine channel. The shared decision writer refuses a
  non-human or non-`evals:approve` decision on an `approval` with `eval_id IS NOT NULL`.
- Telegram inbound is authenticated by the binding's sealed secret-token header (not a deployment-wide
  secret); the deployment-wide `TELEGRAM_BOT_TOKEN`/`TELEGRAM_WEBHOOK_SECRET` vars are retired.
  An approval **and a question** are the same row: a question is an approval.

## 9. Auth and licences

- `Authorization: Bearer` only. **One identity, many memberships, one active tenant per request.** A person
  may hold a `membership` row in several tenants (the table is unique per `(tenant_id, user_id)`); the request
  selects one with the `X-Active-Tenant` header, **resolved only against the caller's own rows** (exact tenant
  id, then exact slug). A header naming a tenant the caller has no row in is `403 active_tenant_not_permitted`
  — indistinguishable from a tenant that does not exist. A caller holding more than one membership that names
  none is `400 active_tenant_required`: the conveyor never guesses a tenant, because an audit row attributed to
  a guessed tenant is not a proof. **The one exception is `GET /api/me`**, which answers `200` with the
  caller's membership list and `active_tenant: null` when no tenant was named — it is how the shell draws the
  tenant switcher, and it acts in no tenant. A caller with exactly one membership needs no header. A licence bearer's
  tenant is the credential's; a header may repeat it, never contradict it (`403`). There is **no** super-admin
  "tenant-admin everywhere" rule: the role is the selected row's.
- Keycloak realm `conveyor`; UI = public PKCE, backend = confidential service account. OIDC only.
- Machine tokens: licence tokens are non-JWT; resolution is fail-closed with a short-TTL in-process cache. A
  JWT-shaped token that fails verification is **never** retried as a licence token.
- App licence: `app_licence` synced by a job from `GET /licenses/active?tenant_id=&app_key=conveyor`; one
  `RequireLicence` extractor; core requests never call the licensing service synchronously.

## 10. Local development and tests

- `compose.yaml`: `pgvector/pgvector:0.8.7-pg19` (Postgres 19 + pgvector), published `127.0.0.1:5439`, database `conveyor_dev`. The app binds
  `0.0.0.0:8930`; **the same port inside and outside a container** — which for Postgres requires the service to
  start it as `command: ["postgres", "-p", "5439"]` (the image defaults to 5432, so a plain `-p 5439:5432`
  mapping would break the rule), and pgbouncer listens on `6439` inside and out.
- Integration tests start their **own** ephemeral `postgres:19` container (CI pins `mirror.gcr.io/library/postgres:19`) on a random host port and remove it at
  teardown. Never `5432`; never the compose database; never a shared cluster database.
- `DATABASE_MIGRATE_URL` points directly at Postgres; `DATABASE_URL` points at PgBouncer. Startup `migrate`
  runs as a separate subcommand, not implicitly in `serve`.
- No mocked transport for behaviour: tests run against real Postgres and a real HTTP server.
- **Dev-auth mode.** `CONVEYOR_DEV_AUTH=1` accepts `Authorization: Bearer dev:<login>` instead of OIDC.
  `<login>` resolves through `membership` by §9's rule: one membership needs no header, several need
  `X-Active-Tenant`, and zero is a `401`.
  The seeder (`migrate --dev-seed`) creates **`dev-a`/`alice`** and **`dev-b`/`bob`**, so `dev:alice` is the
  dev-a principal. Refused when `APP_ENV=production` (a serving process exits non-zero at startup; a worker authenticates nobody and need not refuse). **Every local gate that calls the
  API** starts `serve`/`worker` with the flag and sends that header; a k6 harness reads it from
  `DEV_AUTH_TOKEN`. A headerless request to an authenticated route is a 401, so a gate that omits it is red,
  not anonymous. **The browser needs a cookie, not a header**: in dev-auth mode the app also accepts a
  `conveyor_dev=<login>` cookie (same resolution, same refusals), and the UI shows a dev sign-in only while the
  flag is on. S12's Playwright suite carries that cookie in `storageState`; a spec never drives real OIDC.

## 11. UI

- The stack is decided by S1 (Leptos CSR is the prior; SSR only if measured TTI > 2 s or auth forces cookies).
- The spike lives in `spikes/web/` — **never a workspace member**, deleted after S1 records its decision.
- No slice may assume a UI stack before S1 closes; UI work in S5–S11 is expressed as screens + data
  requirements, not framework code.

## 12. `parity.yaml`

One entry per used feature — **nine keys, all required** (`area` and `evidence_class` were added
2026-11-07 on S00's CONTRACT-CHANGE REQUEST; both are needed because the classification rules rank
evidence and S14 gates per area):

```yaml
- id: P-0001
  app: fr | rm | planka | n8n
  area: board | control-plane | requirements | modelling | documents | channels | copilot | admin | procedures | workflows
  surface: <route, action or flow id>
  source: <path or query>
  evidence: <count / log query / DB row>
  evidence_class: A | B | C | D | E   # A flow-JSON/call-site, B Loki sample, C execution, D row count, E catalogue
  acceptance: <executable check that proves the conveyor does it>
  status: used | rare | unused | dropped
```

Owned by S0, consumed by every slice (`parity_ids`) and by S14 (100 % of `used` items pass).

## 13. Bootstrap without git

`template-rust-service/scripts/rename.sh` uses `git ls-files` and cannot run in a directory that is not a repo.
The workspace is therefore built by hand from the template's **patterns** (Dockerfile shape, `config.rs`,
`error.rs`, tenant extractor, health route, `utoipa` wiring, test harness). `gitops-production/scripts/new-rust-target.sh`
is used later, when the repo is created. Do not `git init` before then.

### 13.1 Working rules in the bootstrap tree (added 2026-11-08, measured)

With no VCS there is no branch, no diff and no recovery, so the tree can hold **one writer at a time**. These
rules exist because three sessions edited this directory in one day: one session's `cargo fmt --all` reformatted
another's files, a half-written `mcp.rs` made the workspace unbuildable for both, and a peer's red was read as a
regression.

- **One writer, one lease.** The current lease is a row in `00-INDEX.md` §Tree lease —
  `session | slice | module dirs | started | released`. Its owner opens it before the first edit and releases it
  after the gate. A peer may **read** anything; it may not edit while the lease is open. A second writer is
  arranged by message, and by splitting the tree by module — never by hoping.
- **Format by crate, never by workspace.** `cargo fmt -p <crate>` (or `-- <paths>`). `cargo fmt --all` is the one
  command that rewrites files you do not own.
- **A gate measures a tree, not a change.** Never run `cargo test --workspace` while another lease is open: it
  compiles that session's half-written files and the result is attributed to whoever ran it.
- **`target/` is shared.** Never `cargo clean` — the rebuild is paid by everyone. Disk relief is
  `target/debug/incremental` only, and it is reported rather than silently taken.
- **No recovery exists.** Read a file in this session before editing it (an overwrite is final), keep edits inside
  the module directories your slice owns, and never "clean up" a file that belongs to another slice's work.
- **The handoff is the only history.** `00-INDEX.md` is updated by the lease owner at the end of a slice, with the
  measured numbers — not with intentions.

## 14. Slice-plan template (every `slices/S*.md` uses exactly this)

Front-matter, then ten sections. No plan may add a section; a plan that needs one returns a
`CONTRACT-CHANGE REQUEST`.

```yaml
---
slice: S05
title: Board
status: planned          # planned | ready | superseded
depends_on: [S03, S04]
spec_sections: ["§5.3", "§6", "§8 S5"]
adds_tables: []
adds_actions: []
adds_events: []
adds_modules: []
parity_ids: PENDING-S0
---
```

1. **Objective** — 2–3 sentences: what exists at the end that does not exist now.
2. **Starting state** — what is already built when this slice starts (≤3 bullets).
3. **Scope** — IN / OUT, explicit; OUT names where the spec puts it instead.
4. **Source material** — table `path | read this | carry | do not carry`, paths verified to exist,
   pinned SHA, symbols not line numbers.
5. **Deliverables** — exact file tree, table DDL (or "none — see 02-DATA-ARCHITECTURE §X"),
   action names with input/output types, endpoints, screens.
6. **Build order** — 10–20 numbered steps, each ≤1 day, each independently testable, each with its command.
7. **Gate** — executable acceptance commands and what must be green. SPEC §8's wording is the floor.
   The block opens with `set -euo pipefail` and **every line is an assertion that exits 0 only when its
   property holds**: a probe for absence is `test -z "$(…)"` or `! grep -q …`, never a command that merely
   prints (a `find | wc -l` that prints `0` asserts nothing, and a bare `lsof` exits 1 when the port is free —
   the desired state). A gate whose exit status cannot go red is not a gate. Where a command legitimately
   returns non-zero in the passing case, the line is rewritten as an assertion; `# fail-open:` is reserved for
   the residue and must be zero.
8. **Traps** — slice-specific, from SPEC §11 plus the measured source traps.
9. **Decisions closed here** — the answers this slice owns, each with a one-line rationale; contract-level
   changes go in a `CONTRACT-CHANGE REQUEST`, never applied.
10. **Open questions** — ≤5, each with a default answer.

Caps: 1,000–1,500 words, hard 1,800; **S06b, S08, S13 and S14 hard 2,400** (each holds two or more phases —
channel in/out, governance vs modelling, engine vs editor, deploy/seed/rehearsal/decommission). **Caps count
narrative prose only**: YAML front-matter, fenced code blocks **and markdown tables** are excluded — the rule
exists because this contract prefers detail in tables ("tables and bullets over prose"), so a table cannot be
both the preferred form and the counted one (2026-11-07: a raw `wc -w` put five plans over a cap that none of
them exceeded in prose; and a later count including tables condemned plans whose whole detail lives in a table).
Measure with: strip front-matter, strip fenced blocks, drop lines starting with `|`, then `wc -w`. Never
restate the SPEC.

`adds_modules` names the **crate/module area the slice fills** (a label for the reader). §1's module list says
where code lives; it is not a whitelist for this field.

**S12 is exempt from the 1,000-word floor** — it is a derived checklist (screens → owning slice → read model →
Playwright spec) and is deliberately thin; it may not invent a screen, action or table.

**The one permitted extension:** S00 is a measurement protocol, not a build slice. It carries two extra
sections — `Classification rules` and `Feature IDs and areas` — because they are the rules by which its output
is judged. They sit **after §8 Traps** as §9 and §10, shifting `Decisions closed here` to §11 and `Open
questions` to §12; the first eight sections keep their contract order. Every other plan uses the ten sections
above exactly.

## 15. Change control

- A slice plan that needs a different cross-slice rule states `CONTRACT-CHANGE REQUEST: <rule> → <proposal> →
  <why>` and does not act on it.
- Names are defined once: a table, action or event appears in exactly one slice's `adds_*` front-matter.
  Later slices reference, never redefine.

## 16. Toolchain and local environment (measured 2026-11-07; **build host 2026-11-09; retired 2026-11-20**)

- ⛔ **The build host and `rbuild` were retired on 2026-11-20 (owner ruling).** No Rust compile runs on local
  hardware — not on m1, media-1 or this machine. The **compile/lint verdict comes from the repository's
  GitHub-hosted `preflight.yml`** (`gh workflow run preflight.yml --ref <branch>`, then the PR's CI is the final
  gate), which is free, parallel and queue-free. Local gates stay sub-second and non-compiling: the git hooks run
  `cargo fmt --all -- --check`, `cargo metadata --locked --format-version 1` and actionlint on changed workflows.
  On m4 only, `~/.claude/scripts/cargo-guard.py` remains the sanctioned route for **interactive** work (a local
  binary, a debugger, a bisect) — never as a gate. A bare compiling `cargo` command is denied by
  `block-local-cargo.py` on every host. The rbuild mechanics formerly described here (the m1 host cluster, the
  per-repo `mkdir` lock, `ALLOW_LOCAL_RUST`) are historical and no longer apply.
- ⛔ **A gate block that invokes `cargo test` is run by CI, not by hand on a laptop.** Locally the same command is
  `~/.claude/scripts/cargo-guard.py test ...` for interactive feedback only; the authoritative run is
  `preflight.yml`. An assertion that needs the database must be a Rust `#[test]` (the harness provisions its own
  Postgres 18), never a `psql` probe in the gate script.

**Historical mechanics (2026-11-07 to 2026-11-20; do not follow).** The bullets below describe the
retired build host and are kept only as the record of how the V1 slices were gated then.

- **Toolchains:** the host runs **rustup 1.99.0**, the exact pin in `rust-toolchain.toml`; `rbuild` invokes the
  rustup path by absolute path and refuses on a version mismatch. Homebrew's rust (1.99.1) ignores
  `rust-toolchain.toml` and must never be what compiles this tree. `wasm32-unknown-unknown`, `trunk` and
  `cargo-leptos` are **not installed** — S01 installs them.
- **Tests get their own Postgres on the host:** `rbuild` starts a throwaway native cluster (`initdb -A trust`
  under `/tmp/rbuild-pg.*`, port 55432+) and points `TEST_DATABASE_URL` at it, tearing it down afterwards.
  `-A trust` is required: both harnesses rewrite the URL with literal `postgres/postgres` superuser credentials
  when creating each test database (§10). ⛔ Do **not** go back to a `--tmpfs` container — a full run died twice
  with `could not write to file base/<oid>/PG_VERSION: No space left on device`, once presenting as a bare
  HTTP 500 from `projects.create`.
- **One build at a time per repo** — a `mkdir` lock on the host (`~/build/<repo>/.rbuild/lock`); a second run
  exits **75** and names the owner. macOS has no `flock`; do not add one.
- **Ports:** app `8930`, compose Postgres `5439`; both free locally on 2026-11-07 (`lsof` empty). Never 8000.
  A cluster binding is re-checked at S02 before use.
- **Docker** 29.9.x is up (measured 29.9.0 on 2026-11-07; an earlier draft froze 29.9.2, a different patch —
  do not chase the patch level). Compose is the **local dev** database only; since 2026-11-09 the *test*
  database is the host's throwaway cluster above, not a container. There is **no bare-metal Postgres on this
  machine** and none may be started (2026-10-21).
- **Disk:** the 84 GiB `target/` is gone and this volume now sits at **22 % used (88 GiB free, 2026-11-09
  measured)** — the reason the build moved. The space pressure that remains is the *source* tree plus wasm and
  Playwright; `df -h` before a heavy download, disk full ⇒ STOP.
- **`check-jsonschema`, `k6` and `sqlx-cli` are not installed.** S00's gate installs the first once with
  `uv tool install check-jsonschema`; S05's load gate installs `k6` (`brew install k6`). **Migrations always
  run through the binary** — interactively `~/.claude/scripts/cargo-guard.py run -p conveyor-server -- migrate`;
  CI runs them in the gate — never `sqlx migrate run`: the binary's `migrate` re-applies the runtime grants after
  the last migration (S02 §5), and `sqlx-cli` is not on this box.
  `npx`, `ruby`, `yq` and `jq` are present (S12's Playwright and this set's YAML/JSON checks).
- **A pinned SHA is a snapshot, not the tip.** `fr@4a579e91` / `fr@6f7c5097`, `nonagenticai_mcp_server@dd2cabf6`
  and `template-rust-service@0c7396a0` are what the plans were written against; `origin/main` moves. Re-read a
  pinned file at its SHA (`git show <sha>:<path>`) or re-capture the tip at the slice's step 0 (S06b does).
  A difference between the tree and a pin is not a plan defect.

## 17. The executor model (added 2026-11-09; implements SPEC D22)

A **work executor** drives a `run`. Two kinds are live (SPEC_V2 §4.5, D46/D61 — renaming V1's
`process` to `procedure` and retiring `external`):

| executor | drives | steps | recorded as |
|---|---|---|---|
| `procedure` | S11/S13 — a published `process` whose steps are `agent \| computed \| gate \| call` | an agent step runs the bounded loop; a computed/tool step invokes one action; a gate parks; a call starts a child run | `run.process_id`, `run_step`, `run.parent_run_id`/`step_id` |
| `internal_agent` | one generation over the compiled prompt, from the binding's pinned release (§22) | one `run_step` (`agent.run`); tools are the release grant ∩ the binding | `run.job_binding_id`/`release_hash`, `run_step`, `inference_call`, `tool_call`, the draft `document`, the `decision` row |

The `external` executor (V1 D21's MCP task) is **retired**, not renamed: SPEC_V2 D61 makes an
external runtime an explicit non-goal until its four conditions hold, and no run pauses when the
agent platform is down (`run.external_ref` stays as a historical column).

- **Two agent roles per capability (added 2026-11-09).** A `capability_agent` row is a **process agent** (one per
  process / card type — the worker that decides, holding the process's domain knowledge) or a **tool agent** (one
  per toolset — the executor that makes the tool calls). The process agent's `allowed_actions` is the tool surface it
  may ask for; the tool agent's is the exact set it executes. The role is a column, not a second table.

- **One persisted spec, resolved before the loop.** `capability_agent` (S15) is the only record of `model_ref`,
  `prompt_ref`, `params`, `allowed_actions`, `max_iterations`, `timeout_secs` for a model-driven executor. S15's run
  wiring stores `run.capability_agent_id` at run creation; the step executor (`process.step`; the job kind S11's `procedure.step` is renamed to by `0035`) resolves that
  row — the run's **process agent** — into `{model, messages, tools, max_turns, capability_agent_id, prompt_ref}` and
  passes it as the `agent.run` step input. **`agent.run` is a pure loop and never queries configuration itself.** A
  step input may lower a cap but may not raise it above the row, and the row may not exceed this section's ceiling.
- **Caps are hard, validated, and typed.** Defaults/maxima: 8/32 turns, 20/50 tool calls, 1200 s (owner ruling 2026-11-29; 300 s before; the turn ceiling raised from 20 to 32 by owner ruling 2026-12-10), agent→agent depth 0.
  `capability_agents.create|update` refuses `max_iterations > 32` or `timeout_secs > 1200`; the executor fails typed
  (`agent.turn_limit`, `agent.tool_limit`, `agent.timeout`) — never silent truncation.
- **Scope is the intersection (model-driven executor).** An action outside `allowed_actions ∩ principal scopes` is
  refused **before** execution (`action-not-found` — corrected 2026-11-09 by owner ruling: S04-D6's non-disclosure wins, because a distinct
`action-not-permitted` tells the caller the tool exists. The registry, `agent_surface` and the copilot all return
`action-not-found`; this sentence was the only place the other name appeared); it is never attempted and audited after the fact. The S10
  projection and `/mcp` `tools/list` apply the same rule. An external executor has no `allowed_actions`; its scope is
  its principal's — since S06d, the tenant's `channel_action_grant` set for the principal's connector
kind (`mcp` for the agent's licence principal), never a hard-coded name list.
- **Prompt discipline.** `prompt_ref` names a **versioned recipe** `<name>@<version>` in the tenant's Postgres
  catalogue (D27, owner ruling 2026-11-09). A version is immutable; a tenant creates a `draft`, activates it (the
  previous active becomes `retired` in the same transaction) or retires a version, and a new run resolves only an
  `active` row. The step executor **compiles** it at run time from the run's sources — the procedure/workflow and
  its step, the capability/agent and role, the project and card, the card's memory, and the bound knowledge packs
  with their selected content — and carries exactly one system message plus
  `{capability_agent_id, prompt_ref, model_ref}` in the `agent.run` step input, so
  `action_invocation.input_hash` and the trace pin what ran, and `inference_call.prompt_sha256` pins the compiled
  text. A required source the surface lacks is `409 capability_not_ready` naming the pin and the section, never an
  empty or ad-hoc prompt. No handler concatenates prompt text ad hoc; the copilot and the prompt audit resolve
  through the same catalogue, and the S21 design (selection + budgets + the `plan` projection) extends this renderer
  without changing the contract. Knowledge targets are resolved in the compile transaction, but retrieval runs
  **after** it commits, through the same path `knowledge.query` uses: one retrieval implementation, no network call
  inside a compile transaction. Source identities are rendered into the text, so the SHA-256 covers them; the
  compiled text is never stored. Laya is not a prompt source — the judge and the decision ladder consume typed step
  facts, and the compiler never calls laya.
- **Readiness before execution.** A run must not start when a binding is unusable: a `required` pack has no resolvable
  leaves, an `allowed_actions` entry is not a registered action, or the `prompt_ref` does not resolve. The refusal is
  `409 capability_not_ready` with `blocking[]`, **before** the first step. `knowledge_degraded` remains the mid-run
  equivalent for a pack that disappears after start. `knowledge.query` refuses
  `409 knowledge_not_ready` before the first call when the capability has no pack binding (`knowledge_unbound`) or
  the knowledge endpoint or credential does not resolve (`knowledge_not_configured`); `errors[]` names each blocker.
  The prompt compiler gives the second answer for a bound capability. `memory.recall` is not in this rule: its cold
  source is optional and degrades with a warning (SPEC_V2 §7.6). `capabilities.get` returns the same `{ready, blocking[]}`
  projection.
- **One memory writer family, with sanctioned runtime exceptions.** `memory.remember` writes a hot row, and
  the card handoff `cards.assign` writes its note through the same `remember_tx` writer in the handoff's
  transaction with `run_id` naming the started run (CONTRACT §27); `memory.record_supersede` appends a
  successor row; `memory.record_expire` updates the validity window
  (`valid_from`/`valid_until`) and `meta.expiry_reason` in place; `memory.record_exclude` appends an exclusion row.
  The `memory.consolidate` job and the `memory.digest_rebuild` action may append one `kind='digest'` row and stamp
  `consolidated_at` — or, when the active set is empty and a prior active digest exists, retire it with an
  empty-state retirement row (`kind='digest'`, `meta.empty: true`, `valid_until = valid_from`) that supersedes the
  old digest; and `record_run_memory` writes `work_package_memory` on every terminal root run of a card (one
  `kind='attempt'`, `source='system'` row through `store::memory::insert_memory_tx` in the same transaction —
  S21 step 6, CONTRACT §24; a failed root run also writes an execution lesson through
  `store::lesson::record_execution_tx` in that transaction, see §24 and `crates/store/src/run.rs:898-974`).
  Nothing else writes SQL. A copilot turn or an `agent.run` step can record what it learned by invoking
  `memory.remember`, never by SQL; beyond the action and `cards.assign`, the sanctioned automatic callers are
  `record_run_memory` (terminal root-run memory) and `record_execution_tx` (failed-root-run execution lessons).
  Hot rows are the record; the digest is derived.
- **The copilot is not a work executor.** S10's turn runner is an interactive, user-scoped loop over the same action
  surface. It uses the tenant default model via `completions.create`, records model/tool calls on
  `conversation_turn.meta`, and needs no `capability_agent`. A card-scoped turn may read the card's capability for
  knowledge; it does not execute the card's run.
- **No second runtime.** The conveyor hosts no model and no embeddings. The care-bus Redis Streams layer (§7) is
  transport between the conveyor's own workers, not a second runtime and never a system of record. `agent` is an
  external executor (D22), never a dependency; a proposal to make the conveyor call it as an internal runtime is a
  change to a taken decision.

## 18. The inference record (added 2026-11-09; implements SPEC D23)

Every model call the conveyor makes leaves one `inference_call` row. It is an **operational audit record, not a
billing source** — the router meters the same call into `billing_service`, which already stores both cache classes,
so a second emission would double-count.

- **The capture seam is the engine, not the caller.** An external `ActionSpec` that expects model usage declares
  `captures_usage = true`; `invoke_external` parses the response's OpenAI `usage` object and writes
  `inference_call` **in the same transaction as `record_bookkeeping`**, so a call and its usage cannot diverge and
  a rolled-back invocation leaves no usage row. Two actions carry it: `completions.create` (S10, **built**) and
  `inference.chat` (S13, **declared — set when that slice lands**). No handler parses `usage` itself, and no second
  writer exists.
- **Cache classes are defined, not inferred.** `cache_status ∈ hit | write | miss | unknown`:
  `cache_read_input_tokens > 0` ⇒ `hit`; `cache_read = 0 ∧ cache_creation > 0` ⇒ `write` (a deliberate warm,
  priced ≈1.25×, **not** a miss); both zero ⇒ `miss`; no `usage` in the response ⇒ `unknown`. **`inference-router`
  has no response cache** — a report or a screen must never call these "inference cache" without the provider
  qualifier, because the only cache in the path is the model provider's prompt cache.
- **Hashes and counts, never bodies.** The row carries `prompt_ref`, `prompt_version` and `prompt_sha256` (of the
  rendered prompt) and no prompt or response text. The router keeps the text; the conveyor keeps the key. A caller
  that needs a verbatim snapshot attaches an S09 `document` id instead.
- **One correlation key.** The engine sends `X-Correlation-Id` on every external model call, and the value is
  stored on the row. Neither side reads the other's database: reconciliation is per-call through that id, and in
  aggregate through billing.
- **Join keys are the caller's job.** `caller_kind` is required, and exactly one of `run_id` / `run_step_id` /
  `conversation_turn_id` accompanies it for `process_step` / `agent_run` / `copilot`. A row
  with no join key is legal only for `other`, so "whose call was this" is always answerable.
- **The audit proposes; it never writes the surface it audits.** `prompt_audit_finding.status` moves
  `open → accepted | rejected` through `prompt_findings.decide` (`accept` or `reject`; every decision is a
  person's, a same-decision replay is a no-op and a different decision is `409 prompt_finding.already_decided`);
  `accepted → applied` is written only by the explicit `prompt_findings.apply` (`prompts:write`) for a recipe
  finding. `apply` rewrites or removes the recorded `System` section (`rewrite`/`remove`) or appends a new
  `System` section (`add`), and creates the recipe's next **draft** version through the catalogue, never
  activating it — activation still runs the high-confidence gate. It refuses a finding that is not accepted (`409 prompt_finding.already_decided`), a
  non-recipe finding, a non-mechanical action or removal of the recipe's last section (`409 prompt_finding.not_applicable`), a section that moved or
  changed since the audit (`409 prompt_finding.stale`, unless `allow_stale` is true and the section still exists),
  and an existing draft (`409 prompt.draft_exists`). A process finding's rewrite remains an ordinary
  `processes.update` on the draft. The `prompt_audits.*` actions and `prompt_findings.list`/`.decide` hold
  `inference:read`/`inference:write`, never `prompts:write`; among the audit/finding actions, only the
  person-triggered `prompt_findings.apply` holds `prompts:write` (the `prompt_recipes.*` catalogue actions
  hold it separately), and no action lets the audit edit a surface on its own.
- **The audit is a job, not a runtime.** `prompt_audits.start` enqueues `prompt_audit.run`: deterministic
  inventory over the scope's surfaces — `processes` (process title/description and every string leaf of a step's
  `input_template`, locations `process:<id>` / `process_step:<id>`), `actions` (declared, not auditable:
  `ActionSpec` carries no authored description, so it yields no findings), `copilot` (the tenant's compiled
  `copilot_system@1` prompt) and `recipe` (each key's active version and latest draft, or the exact versions
  named in `prompt_refs`; literal `System` sections, location `recipe:<key>@<version>#<position>`, with the
  server-computed recipe identity) — and signal scan, then **one bounded `completions.create`** call against the
  built-in versioned prompt `prompt_audit@1`. The prompt version is
  stored on the audit row, so every finding is attributable to the prompt that produced it (§17's `prompt_ref`
  rule, applied here first). No tool loop, no `capability_agent`, no new executor.
- **Two triggers, one policy.** A tenant configures *after N executions* in `tenant.settings.prompt_audit`
  (`{enabled, after_executions, surfaces, target_model}`) through the existing `tenants.update_settings`. The policy
  is enforced **at capture time**: after the engine writes an `inference_call`, it counts the tenant's rows since
  the last audit (excluding `call_role='audit'` calls) and, when the threshold is reached, inserts the
  queued audit and its one job inside the same transaction — **the ledger is the counter**, so the trigger cannot
  drift from the thing it counts. `target_model` is required for an event-created audit (the row's `target_model`
  is NOT NULL); an enabled policy without one is not armed and the capture seam logs and skips, never guesses.
  `prompt_audits.start` is the manual trigger for a person or the kata. A draft is not on the cadence at all: it is
  checked **at publish and at activation** — `processes.publish` runs the deterministic draft check and refuses a
  `high`-confidence finding with `422 process_audit_findings`, while `prompt_recipes.activate` runs the same scan
  over the recipe version and refuses with `422 prompt_audit_findings` — unless the caller sends
  `acknowledge_findings: true`; that override is recorded on the publish's or activation's `audit_event`.
  `prompt_audits.check` exposes the synchronous process-draft check and persists nothing.
- **Kata needs no new surface.** Kata's prompt artifacts are procedures in the kata tenant; the audit takes a
  tenant scope like any other, and `prompt_audits.start` is the seam the kata's change/replay loop calls. The
  **kata-executor is the consumer** of a finding: it reads `prompt_findings.list` and starts the next audit itself,
  which is why the findings are a feed rather than a report nobody reads. The kata domain stays outside this spec
  (`02-DATA-ARCHITECTURE §7`).
- **What this asks of the two services, and what it does not.** `inference-router` (at its Rust rewrite) must
  **preserve the `usage` object** — `prompt_tokens`, `completion_tokens`, `total_tokens`,
  `cache_creation_input_tokens`, `cache_read_input_tokens` — and **keep accepting `X-Correlation-Id`**. That is the
  whole ask; it needs no cache endpoint, no new response field and no tenant delegation, and the conveyor never
  reads its ledger. `billing_service` needs **nothing**: it already stores both cache classes on
  `billing_cost_events`, and §4's "never absorbed" stands. ⚠️ Stated as a consequence, not a requirement: the
  router's own `inference_call` ledger carries **no token columns**, so a cross-service reconciliation is per-call
  by `correlation_id` only, and in aggregate through billing — do not plan a report that joins the two ledgers on
  numbers.

## 19. The benchmark harness (added 2026-11-09; implements SPEC D24)

`conveyor-bench` is **absorbed**, not integrated: the conveyor is the only harness — seed, produce, sandbox,
grade, compare, display. There is no Python in the product, no external runner and no second service.

- **The dataset is a hashed seed artifact**, never a network call at run time. `seed/benchmark/<slug>.json`
  carries the pinned dataset identity (`dataset`, `dataset_revision`, `seed_sha256`), the image-lock hash, the
  `swebench_version` whose semantics are reproduced, and one row per instance **including the `eval_script`**,
  generated at seed time by the conveyor's own Rust port of swebench 5.0.2's `make_test_spec` (a byte-for-byte
  transform; a golden test pins it to the harness, which runs once in development as the oracle and never in the
  build or the image).
  A suite is immutable: re-seeding the same slug with different hashes is `409 suite_seed_conflict`.
- **Answers are grader-only, with one recorded session exception (owner, 2026-12-06).** `gold_patch`,
  `test_patch`, `FAIL_TO_PASS`, `PASS_TO_PASS` and `eval_script` live on `benchmark_instance` and are read by the
  grader. A producer's model request reads only `problem_statement`, `repo`, `base_commit` and `oracle_files`; no
  action returns the answer fields, and no benchmark action is grantable to a machine channel. The exception is the measured case
  session, labelled `files+test`: the agent in a per-case sandbox session may receive the case's `test_patch`,
  `FAIL_TO_PASS` and the test command extracted from `eval_script`. The `gold_patch`, `PASS_TO_PASS` and the
  `eval_script` document itself remain grader-only — no action returns them and no session tool surface includes
  them. Nothing else that runs model code can read the answer key.
- **The grader is the only authority.** `resolved` is computed by the conveyor's port of swebench's rule for the
  suite's pinned semantics — never by the producer, never by a person. The ladder, in order: apply-fail marker
  before the eval marker ⇒ `apply_failed`; no eval marker ⇒ `infra_error`; timeout marker ⇒ `eval_timeout`;
  otherwise parse the test statuses; every `FAIL_TO_PASS` passed and every `PASS_TO_PASS` still passes ⇒
  `resolved`, else `unresolved`. No statuses parsed **and** no end-of-test marker ⇒ `infra_error` (the eval was
  cut off); no statuses with the end marker ⇒ `unresolved` (the code emitted none). An infra fault is never
  published as a model failure.
- **Parser parity is a test, not a claim.** The banked eval logs must reproduce the banked verdicts exactly, and
  the banked control runs their known answers (gold 50/50, empty 0/50). A parser that cannot match fails the
  build. One parser per repo in the suite; the parser version is part of the suite identity.
- **A run is `arm × subject`.** `arm ∈ gold | empty | baseline | conveyor`; `subject_kind ∈ suite |
  capability_agent | process`, and a `conveyor` run pins the executor version it measured. `conveyor` is
  refused with `409 arm_not_ready` until S13/S15 land. Gold and empty are the controls that make any number
  publishable: `control_ok=false` is recorded and shown, the run is never deleted, and its number is never
  presented as a score.
- **`no_attempt` is never a model failure.** It is withheld from the graded denominator, exactly as the old
  harness did; an outage must not be published as a model result.
- **Compare is exact and refuses.** Two-sided McNemar over the paired graded instances
  (`p = min(1, 2·Σ_{i≤min(b,c)} C(n,i)/2^n)`); `comparable:false` (200, with the reason) when the suite, oracle
  or prompt differ — **not the pipeline, which is what is being compared** — or when either run is a control
  that missed. Missing pairs are reported (`missing_in_one`), never silently dropped; a differing model is
  disclosed, not refused.

  A benchmark run may declare its verdict metric before it starts: `verdict_metric = graded | all_cases`
  (default `graded`, declared only on a candidate started with `baseline_run_id`, and `all_cases` is refused
  over a subset). `all_cases` pairs every suite instance: `resolved` is the grader's `resolved`; any other
  terminal outcome — including a producer `no_attempt` from the run's own turn/tool/attempt limits — is
  unresolved; only a grader `infra_error` is excluded and reported. The graded pairing (CONTRACT §19's existing
  one) is unchanged and remains the default (owner 2026-12-11).
- **The significance limit is one tenant setting.** `settings.benchmark_limits.significance_alpha` (default 0.05,
  above 0 and at most 0.10) is read by `benchmark_runs.compare` and `benchmark_runs.trend`, and both answers carry
  it as `significance_alpha`; the improvement job judges by the value its comparison carries. Lowering it is free.
  Raising it is refused `409 threshold_unmeasured` until the tenant's ledger holds one judged, comparable pair of
  finished runs — the `metrics.threshold_update` rule. A recorded verdict is never re-judged; the trend's
  `regression` flag follows the setting in force.
- **One driver.** `benchmark.run.poll` is the only writer of a run's progress — it starts up to `concurrency`
  cases, polls running sandbox Jobs, captures logs, grades and finalises, then re-enqueues the next tick as a
  new job (`max_attempts = 1`, per-tick dedupe key). `benchmark.reap` fails a run whose
  `last_polled_at` is stale and deletes its orphaned Jobs. A stall is a dead driver, not 30 minutes of case
  silence: a 50-instance run legitimately takes hours.
- **The run limits are tenant settings under a hard ceiling.** `settings.benchmark_limits` may set
  `default_concurrency` (5), `max_concurrency` (10), `default_max_tool_calls` (24) and `max_tool_calls` (50); the
  value in brackets is the default and, for the two maxima, also the ceiling no tenant may exceed.
  `benchmark_runs.start` pins the resolved values on the run, so a later change does not reach it.
- **Sandbox isolation.** Untrusted patches run only in a `batch/v1` Job in the sandbox namespace: no service
  account token, no host mounts, CPU/memory/ephemeral-storage caps, a pod deadline, and the instance image by
  digest from the lock. The conveyor never executes test code in its own pod. Job and ConfigMap names are
  deterministic (`swb-<run8>-<instance-slug>`), so a repeated create is a reattach, not a second job.
- **The sandbox is fail-closed.** No configured namespace or client ⇒ `503 benchmark_sandbox_not_configured`
  before any case starts. A missing image, an over-1-MiB ConfigMap or an unreachable API is a typed refusal,
  never a silently empty patch.
- **Kata is a consumer, not a second runtime.** The improvement loop invokes exactly the actions a person would
  (start → observe `benchmark_run.changed` / `benchmark_runs.get` → `compare` → keep or revert); `promote` marks a
  run as the suite's baseline. The loop's verdict is data, not a hidden state machine.
- **No bodies in events.** `benchmark_run.changed` carries status and counts; `benchmark_case.recorded` carries
  the instance and verdict. Patches are bounded rows (256 KiB, over is a typed 422) and logs are S09 documents.

## 20. The eval record (added 2026-11-09; implements SPEC D25/D26)

An **eval** measures one Claude-powered flow. It is the native form of the `claude-api` `build-eval`,
`eval-audit` and `eval-hillclimb` methods, exactly as §18 is the native form of `prompt-audit`; S19 builds the
instrument and the report, S20 builds the climb.

- **One eval, one flow.** A second flow is a second eval, never a second case set on the same row. A grand unified
  benchmark is the method's named failure.
- **The subject is a registered action.** `eval.subject_kind ∈ completions | copilot | process | external |
  agent_run | prompt` (the sixth kind, `prompt`, is added by `migrations/0221_eval_prompt_subject.sql`; there is no
  `memory` subject kind). A `prompt` subject requires `eval.prompt_ref` to pin `<key>@<version>` and
  `entry_action = completions.create`, and runs the recipe's compiled text through `completions.create`;
  `agent_run` requires `entry_action = agent.run` and runs through that loop. The runner invokes the action through
  the ordinary engine and records the `action_invocation_id` (and the `run_id`, when the subject produced one). It
  never reconstructs a model call: re-implementing the app measures a second implementation, which is the one
  thing an eval must not do.
- **The instrument is versioned.** `eval` is the logical flow; `eval_version` freezes its case set, metrics,
  graders, prices and harness paths under one `digest`; `eval_run` names a version. **A comparison across two
  versions, graders or splits is refused** (`409 not_comparable`) — scores from before and after a grader change
  are not comparable.
- **Two sign-offs are `approval` rows**, `gate='eval_inputs'` and `gate='eval_grading'`, carrying `eval_id` and
  `approval.meta.artifact_sha256`. `eval_runs.start` fails closed `409 eval_not_ready` naming every missing gate.
  **Editing the instrument after a sign-off voids it** — the digest no longer matches, and the gate reopens.
  §9's one-primitive rule is why there is no second escalation store; `approval_id` inherits the web, Telegram and
  MCP decision paths and the `decided_by_kind` audit for free.
- **`uq_appr_eval_pending` is the concurrency guarantee**, not a pre-check: `UNIQUE (tenant_id, eval_id, gate)
  WHERE status='pending' AND eval_id IS NOT NULL`. `uq_appr_pending` cannot cover this case — `run_id` is NULL for
  an eval gate and Postgres treats NULLs as distinct, so a `meta`-only gate would admit two pending sign-offs on
  one eval.
- **`evals:approve` is separate from `evals:write`.** Building is not signing. The sign-off **decision**, the run
  start, and a `test`-split trace read all require it, and **none of them can be granted to a machine
  channel** (`ActionSpec::machine_forbidden`; the S06d connector standard replaced `AGENT_TOOLS`). It is granted to
  `owner`/`admin` and **not** to `kata_executor` — a role held only by a machine principal cannot be a sign-off
  scope, or §9's "a sign-off a machine can give is not a sign-off" becomes false one role at a time. Requesting a
  sign-off needs only `evals:write`; deciding it needs `evals:approve` (and no machine may request one). The held-out wall is data access rather
  than a prompt instruction.
- **The answer key is structurally unreachable.** `expected` is write-only: no action returns it, the subject-input
  type has no such field (so a handler cannot pass it by accident), and no answer-key action is agent-reachable.
  This is the §17 readiness rule's sibling — correctness enforced by a type, not by discipline.
- **One `job` per `(case, rep)`**, `dedupe_key = <run_id>:<case_id>:<rep>`. A failed attempt writes
  `eval_attempt_error` — the `errors.jsonl` sidecar — with its failure class
  (`refusal|harness|serving|timeout|served_model_mismatch|grader`), `attempt`, `retry_count` and, when the call
  completed, its `model`/`usage`; it **never** writes `eval_case_result`, because a row at that slot would make
  resume skip the case forever and would score plumbing as a model failure.
- **Every result carries `model` from the response**, `usage`, and `grade` as an object keyed by metric id
  whenever more than one quality metric is declared. `status ∈ ok | truncated`; a clipped answer is counted,
  excluded from the mean, and never scored as wrong. The per-metric mean, the CI and the per-tag breakdown are
  **computed in Rust from the rows** — `grade` is never a SQL aggregate target. `trajectory/scores.tsv` in the
  skill is a derived artifact for the same reason and has no equivalent column here.
- **Nothing stores cost.** It is derived at read time from `inference_call` (`caller_kind='eval'`,
  `eval_run_id`) plus the judge's own `judge_model`/`judge_usage`, with cache writes at 1.25× input and reads at
  0.1×. A maintained counter would drift from the rows it counts, and D23 already forbids emitting cost.
- **The split is drawn once**, at random and stratified by `tags[0]` — never by baseline score — and locked by
  `eval_version.split_sha256`. Re-drawing is `409 split_locked`. A train slice selected for low scores
  guarantees regression to the mean and a flat held-out number, which is the failure the split exists to prevent.
- **The analyzer sees train transcripts only; the headline is test.** `eval_climbs.round` records the trace ids
  it handed over, and a round citing a `test` id is void. The wall is enforced at the scope, not in the prompt.
- **A grader fix is a regrade, never an edit in place.** `eval_runs.regrade {source_run_id, change_md?}`
  (`evals:approve`) creates a **new** `eval_run` under the eval's **current version** and enqueues one
  `eval.regrade` job per stored slot. The job reads the source `eval_trace`, grades the captured `output`
  against the new version's metrics and **never invokes the subject** — so `usage` is empty on the new result
  (the call was billed on the source run) and `judge_usage` carries the regrade's own cost. Slots are matched
  by `eval_case.ordinal` (a version clones cases to new ids and keeps ordinals); an ordinal whose `input`
  changed is counted `not_regradable`, never graded. The source's own version is refused
  (`409 version_unchanged`), because a regrade exists to change the instrument. Since a comparison across two
  versions is refused, a grader change means **regrade every arm, then compare new-vs-new** — a new grade is
  never compared against the run it replaced.
- **The transcript carries the output it graded.** The assistant turn stores `content` **and** the raw
  `output`, so a later regrade grades the same value the original run did. A transcript without it (written
  before this capture, or too large to store) is not regradable: the slot is skipped and counted, never
  guessed.
- **The climb's stopping defaults are tenant settings, and only tighten.** `settings.eval_climb` may set
  `plateau_k` (3, never below 3), `flat_rounds_before_triage` (2, at most 2) and `flat_rounds_before_refusal`
  (3, at most 3); D26's values are the defaults. `eval_climbs.start` signs them in the plan and pins moved walls
  on `eval_climb.goal.stall`, so a later settings change does not reach a climb that has started.
- **The climb's report is a column, not a derived view**: `eval_climb.narrative_md` (migration `0029`) is
  rewritten by `eval_climbs.stop` — status table, the four-part summary and the named winner. A cost goal
  names its **cheapest kept** round; a quality goal names its **highest held-out** kept round.
- **Traces are one row per result**, `eval_trace.turns` as the skill's exact
  `system|user|assistant|tool_call|tool_result` list. No base64: a binary payload is an S09 `document` and an
  `attachments.ref`. `turns` is capped, and case text is untrusted input — it is data until a view renders it,
  and no view may render it as HTML.
- **Retention:** `eval_trace` at 90 days (it is the bulk); `eval`/`eval_version`/`eval_case`/`eval_metric`/
  `eval_case_result`/`eval_audit` live with the eval, because a re-run against a pruned case set measures
  nothing.


## 21. Processes, steps, SOPs and the process map (added 2026-11-09; amended as built 2026-11-10; implements SPEC D6/D20/D22/D28/D29/D30)

The DAG is **not the top-level executor**: execution is an ordered list of steps, and the DAG returns only as the
**user-facing process map**. The workflow engine (`crates/workflow`, the `workflow` table) is **retained** (owner
ruling 2026-11-09) as the **tool-sequence executor** a process `call` step can name; it is not a second top-level
executor.

- **Storage (migration `0035_process_tree.sql`).** S11's `procedure` is **renamed `process`** and `procedure_step` → `process_step`;
  a **new `procedure` table is the SOP** (definition of ready / done / acceptance / inspection), so the word
  *procedure* means the SOP, never the sequence. `process_map` is a fourth, versioned document table. `0035` also
  moves `inference_call.caller_kind` `procedure_step` → `process_step`. S13's second migration is
  `0036_s19_output_grade.sql`. **The train's `0033_d23_eval_caller` and `0034_s18_kata_arm` keep their numbers, and
  there is NO drop migration:** the workflow engine is retained — `workflow`, `run.workflow_id`, `workflows.*`,
  `workflow_runs.*` and its job kinds stay.
- **A step** (`process_step`) is one of four kinds: `agent` (a process agent runs the bounded `agent.run` loop),
  `computed` (one action), `gate` (an approval parks the run in `waiting_approval`; a gate names no action, and an
  approval records the decision as the step's output), `call` (a child run, depth ≤3 — `child_process_key`
  resolves **process-first, workflow-second**, so the retained engine is the tool-sequence fallback).
  `actor ∈ process_agent | tool_agent | system | human`; `capability_id` names the owning capability;
  `process_agent_id` the worker; `procedure_id` the SOP; `on_result ∈ continue | fail | retry`, bounded.
  **As built (2026-11-10):** both starts run on the executor's transaction (`process_runs.start` for a process;
  `start_published_tx`'s child branch for a workflow), the child id is stored in `run_step.output`, the poll
  re-reads the child by id under its own `call` tag and counter, a succeeded child's last step output is judged,
  a failed/cancelled child applies `on_result`, cancelling a run cancels its descendants, and `err.card` is
  root-only (a child's failure is its parent step's business).
- **A procedure (SOP)** is versioned and reusable: `definition_of_ready` (inputs/preconditions), 
  `definition_of_done` (outputs/checks), `acceptance_criteria`, `inspection` (the judge and its config) and
  `outputs`. A step's output is **judged before the step is done**.
- **A process** is versioned, tenant-authored or from the default catalogue, bound to a project type (and a card
  type/list or phase), and declares its **user-facing `outputs`** — what a person sees when it completes. System
  capabilities (`project_management`, `kanban_coach`, `kata`) are fixed; every other capability, process, SOP and
  map is tenant data (D29). The 280 `(card_type, list)` processes are the default catalogue. **As built
  (2026-11-10):** 70 type files / 280 processes / 350 SOPs, loaded by `crates/store/src/process_seed.rs`
  (`serde_yaml` + `include_dir`; `apply_all` after `migrate --seed`, `apply_type` for the dev fixture's start
  process), with `seed/processes/manifest.yaml` as the generated 280-entry index.
- **The process map** (`process_map`) is a versioned document `{schema, nodes:[{id, kind, ref, label, position}],
  edges:[{from, to, label?}]}` with `kind ∈ process | capability | phase | milestone`, bound to a project type.
  It is **declarative**: it does not execute and cannot reorder a step; the PM plans from it and the UI renders
  the project's live position. A prescribed sequence of external API calls is a process whose steps are tool
  calls, not a second execution model.
- **The judge (D28).** A step's inspection names `laya`, an S19 eval, or a `checker`. The judge is an external action against the estate's laya service at `https://api.nonagentic.ai/laya`,
  authenticated with the conveyor's laya licence by a typed client — never a plain unauthenticated HTTP call; the request carries the step output, the SOP's acceptance
  criteria and the card's facts. The verdict is `{score, accepted, reason}` (the confidence margin is the signal,
  not the label). **On reject the same step reruns with laya's reason added** (at most 2 rejects), then the card
  goes **BLOCKED → the coach**. **A laya outage waits** — never fails open, never counted as a reject — and the
  wait is **bounded**. The verdict
  is recorded on `run_step.judge` (decision, score/margin, reason, criteria, output hash), so acceptance is
  auditable and replayable. **As built (2026-11-10):** the judge runs inside the step executor as
  `checker | laya | eval`; a reject reruns the same position with the reason (the SOP's `max_rejects`, default 2),
  an exhausted budget fails the run (→ `err.card` → the coach), and an outage **parks** the step and re-enqueues
  it — never fails open, never counts as a reject. Past `JUDGE_MAX_PARKS` (64) parks the step is recorded failed
  with `judge_unavailable` and its ordinary `on_result` applies: `fail` (the default) fails the run, so the card
  goes BLOCKED and the coach is notified; `continue` skips the step. That is a failure **closed**, not an open
  one — no unjudged output is ever accepted.
- **Publish validation:** steps ordered and contiguous; every computed/tool step names a registered action; every
  agent step names a `capability_agent(role='process_agent')` whose `allowed_actions` are registered; every gate
  names a gate code; every call names a published process and depth ≤3; every step's SOP resolves; every map node
  resolves to a published process/capability/phase; a system capability's process cannot be deleted or reordered.
  A draft that fails is `422`, never a run that silently skips a step.
- **The run tree:** `run.parent_run_id`, `run.step_id` (the `process_step` that started it), `run.depth` (0..3).
  One live **root** run per card (`uq_run_live ... WHERE parent_run_id IS NULL`); one live per project when
  card-less; one live **child** per `(parent_run_id, step_id)` and one row per attempt. A live parent may start a
  child on the same card — the coach and `cap.*` calls. Cancel cascades; a child's failure does not re-fire the
  parent's `err.card`.
- **The computed set stays in Rust:** `projects.create` creates the project + board + start card
  (`project_start_request_analysis`, intake) in one transaction and emits `card.created` (the
  `conveyor.start` webhook is retired). It starts a root run **only when the tenant has published a
  start process**: there is no universal tenant seed (a tenant may run accounting, marketing or
  human project management). The move step is a computed action; `wip.pull` reacts to `card.moved` and
  keeps `may_move` as the guard; `err.card` runs on `run.failed` — BLOCKED lane + comment + a coach root run;
  approval routing is the gate resume. The hook route and `CONVEYOR_HOOK_SECRET` are deleted.
- **The bus (§7) is the step transport.** A step attempt is published as `work.requested`; a process agent
  consumes it, calls its tool agents (`tool.call`/`tool.response`), and answers `work.succeeded|failed`. Postgres
  `run`/`run_step` are the record; the outbox re-delivers after a Redis loss. **As built (2026-11-10):**
  `crates/bus` (envelope, groups `process|tool`, 5 deliveries → `bus:dead`, the relay from `event` by `seq` with
  `bus_stream_id`/`published_at`), with the `process.step` job as the Redis-absent fallback.
- **Pins.** S17/S18's subject is the **process** (`process_id`); the old `procedure_id` pin migrates. A procedure
  (SOP) is not a measured subject — the process is.

## 22. The internal executor runtime (added 2026-11-22; S21 step 4, issue #581)

A `run` dispatches on its **binding's** `executor_kind`. The domain registry
(`conveyor_domain::executor::Registry`) is the contract authority — it validates the binding at
creation and again at dispatch — and the execution map (`conveyor_actions::executor`) serves the
kinds this build implements. A new kind is one `RunExecutor` implementation and one registration;
neither the worker, the run store nor the request loop matches on a kind.

**Resolution order, before any model, tool or laya call.** `run.execute` reads the run's
`job_binding_id`. No binding → the T0 start hook (`queued → running`, no step). A binding → the
binding must be `active`, its pinned release `published`, the snapshot hash equal to
`release_hash`, and the kind served. Any failure is a **terminal run failure** with a typed
`error_class` (`job_binding_stale`, `executor_unknown_kind`, `executor_kind_unsupported`,
`capability_not_ready`, `tool_not_ready`); the job returns success, so a refusal is never retried.
A plain run on a `procedure` binding is refused `executor_kind_unsupported` naming
`process_runs.start`; the procedure start path stays single.

**The frozen release is the execution authority.** `model_ref`, `prompt_recipe`, the loop caps and
the tool grants come from `job_binding.release_snapshot.anatomy`; the live `capability_agent` row
supplies its `allowed_actions` and caps as an outer ceiling. The effective value is the release's
when present, else the row's; a cap is the minimum of the two and the platform maximum. The same
effective values feed the compiled prompt's capability section, so the text and the call agree.

**One step, one loop, one compiler, one draft.** An `internal_agent` run materialises exactly one
`run_step` (position 1, attempt 1, action `agent.run`), compiled by `prompt::compile_for_run` (the
one compiler) and driven by `workflow::agent::drive` (the one capped loop). A plain run has no
process, so the release's `job_key`, title, charter, `procedure_ref` and authority render as the
Request source in the existing `process` section; a missing required section refuses
`capability_not_ready` naming it, before the call. The generation output is an unattached
`document` with `meta.generated = true`; `documents.update` refuses to re-attach it and
`ladder.apply_draft` with an accepted decision bound to that draft (§23) is the only apply path.
Generation never moves a card.

**The gate.** The effective kind-wide `gate.precheck` policy is the one question set. No policy →
no laya call, `run_step.judge = no_policy`, the run succeeds with the draft. A policy → one
`laya.judge` with the draft as `state` and the policy's authored question/criteria, then one
`decision` row through `ladder.evaluate` pinning the option-set, policy, refinement and laya-config
versions, the answer, confidence, latency and input hash. `accepted` → succeed; `refused` →
`laya_refused`; below threshold per the policy's action (`block`, `annotate`, `handover` → the run
parks `waiting_approval` and a card-scoped `executor` approval naming the draft is opened, §23). An
outage follows `fail_policy` through `ladder::unavailable` and never records a counterfactual
decision; unavailable is never a pass on a closed gate.

**The grant.** The release's `anatomy.grants` is the typed operation allowlist
`{op, variant, max_side_effect, enabled}`, parsed and refused `422 release.anatomy_invalid` at
`job_releases.publish`, inside the release hash. The model's tool surface is
`bound_tools(run) ∩ enabled(grants) ∩ effect ≤ min(grant.max_side_effect, binding.effect_ceiling)`,
gated by `tools.call` in `allowed_actions`. An enabled grant op with no published bound tool is
`tool_not_ready` before the model call; a tool above either ceiling is narrowed off the surface; a
name never offered is refused `action-not-found` by the loop and writes no `tool_call`. The binding
has no op column and cannot widen the grant; the release carries no tool content.

**Retries.** DB errors and 5xx router/laya responses are retryable under the same idempotency
prefix (`turn{N}`, `tool{N}`, `draft`, `judge`, `decision`); every typed refusal is recorded on the
run and finishes the job. A failure emits one `run.failed` and enqueues the existing `err.card`
trigger; a success emits one `run.succeeded`.

## 23. The applying gate (added 2026-11-22; S21 step 5, issue #590)

**A handover parks, it does not fail.** The `gate.precheck` handover opens its `executor` approval
in the same transaction that finishes the step: the run moves `running → waiting_approval` through
`store::approval::open_gate_with_meta_tx`, the step is `succeeded` with the draft output and its
judge, and the draft stays unattached. The approval inherits the run's `card_id` and `project_id`
and carries `meta = {run_id, gate, draft_document_id, prompt_sha256, position, attempt, threshold,
policy_id, laya_config_id}`. A retried `run.execute` is a no-op: the run has left `queued`.

**An `executor` gate is a person's act.** The one approval writer (`record_decision_tx`) refuses a
non-human `decided_by_kind` for `approval.kind = 'executor'`, exactly as it does for an eval gate.
On approval it records one ladder decision in the same transaction: `rung=human`,
`kind=gate.draft_apply`, `answer="approved"`, `outcome=accepted`, `approval_id`, the run's
`card_id`, and `meta` naming the same draft. The decision and the `approval_decision` commit
together or not at all.

**The apply gate.** `ladder.record` refuses `rung=human` unless the actor is a person
(`actor_kind = "user"`) and, when an approval is cited, that approval is `approved` and has an
approve `approval_decision`. `ladder.apply_draft` accepts only a generated draft, an accepted
non-rule decision of `gate.precheck` (L1) or `gate.draft_apply` (L3), and a decision whose `meta`
names this exact draft (`draft_document_id`; `prompt_sha256` and `run_id` must match when the
document carries them). A generic accepted decision on the card is refused
`422 draft_requires_gate`. `documents.update` remains closed to generated drafts, so there is no
second path.

**The resume.** Approval settles `waiting_approval → running` and enqueues the `run.resume` job
(`{run_id, approval_id, decision_id}`, dedupe `run.resume:{run_id}:{approval_id}`). The worker calls
the same `apply_draft_tx` the action uses, attaches the draft to the run's card, finishes the run
`succeeded`, and emits one `run.succeeded`. It never calls the model: the step already holds the
draft, the inference call and the hash. A terminal run or a non-approved approval is a quiet no-op;
inconsistent stored state finishes the run `failed` with `draft_apply_invalid`. A rejection cancels
the run through the generic approval path; expiry cancels a still-`waiting_approval` run with
`approval_expired`. Neither records a ladder decision.

## 24. The work package's run (added 2026-11-22; S21 step 6, issue #599; implements SPEC_V2 §4.4, §5.1, §6.6.4, §7.6)

**The card names its binding.** `card.job_binding_id` (the column from `0040_organisation`) is the
work package's assignment. `cards.create` and `cards.update` accept it: the id must resolve in the
caller's tenant and be `active`, or the write is refused `422 job_binding_unusable`. `CardOut` and
every card read expose it. `cards.duplicate` does not copy it — an assignment is not content.

**A run inherits the card's binding.** `runs.create` uses the request's `job_binding_id` when it is
present; when it is absent and the card names one, the card's binding is used. A request naming a
different binding than the card's is refused `422 card_binding_mismatch` before the INSERT. A card
with no binding keeps the plain-run path; `projects.execute` dispatches the tenant's published
start process (`project_start_request_analysis.READY`) on the project's start card, not a
card-less run (#2609). The
retired-binding and stale-pin checks stay in `insert_run_tx`, the one writer — inheritance adds no
second check path.

**The terminal root run records its memory.** When a run reaches a terminal state and is
card-scoped and a root (`parent_run_id IS NULL`), the terminal transition inserts exactly one
`work_package_memory` row in the same transaction: `kind='attempt'`, `source='system'`, `run_id`
set, the body naming the attempt and its outcome, and `meta` carrying the status and error class.
The existing `memory.consolidate` job is then enqueued keyed by the card and the triggering row or
run (`dedupe_key = memory.consolidate:{card_id}:{trigger_id}`), so the digest is built from real
hot rows and a new trigger arriving mid-flight is not swallowed. A failed root run also proposes
its execution lesson in the same transaction (`store::lesson::record_execution_tx`, meta
`trigger = "failed_run"`); a lesson is never auto-reviewed or promoted. A child run and a
card-less run write no `work_package_memory` row and enqueue no consolidation job: a child shares
its parent's card and is part of the parent's attempt, and a card-less run has no work package —
but a failed root run, card-less included, still records its execution lesson before that card
guard (`crates/store/src/run.rs`). This is the sanctioned runtime writer named in §17;
`memory.remember` remains the one **action** for a caller to record what it learned (the
record lifecycle actions in §17 curate existing rows).

**What a card's run reads back.** The prompt's memory source selects the card's newest active
kind-matching hot rows (`[attempt/system#<id>] …`). While the selector enables a valid active leaf
digest — an active digest whose metadata `content_hash` matches the hash of the current active
non-digest rows, both read in one MVCC snapshot — the rows that digest actually rendered are
suppressed only when `include_digest` is enabled, the digest is valid and active, and the
non-covered kind-matching active rows leave room within the row limit (`non_covered_kind_ok <
limit`): exactly the ids in its stored `meta.row_ids`; a legacy digest without a readable
`row_ids` array falls back to suppressing every row with `consolidated_at IS NOT NULL`, and rows
dropped by the extreme fallback (`meta.dropped_row_ids`) are never in `row_ids` and stay hot. When
no valid active digest exists (missing, inactive, retired or hash-stale) or `include_digest` is
false, all active rows, consolidated included, are eligible. When non-covered rows fill the limit,
covered rows are not suppressed: all active rows remain candidates, the newest active rows are
selected directly, and the digest is reported truncated (`decision: truncated`,
`code: memory_limit`).
The compiled text is never stored; the row ids are part of the prompt hash, and the digest is
derived, never the record.

**Every terminal path records it.** A process run (`process_runs.start`) reaches the same row
through its own terminal paths — `process.step` finishes through `transition_run_tx`/`fail_run_tx` —
and both reap sweeps (`run.reap`'s `run.execute` half and its `process.step` half) record their
reaped runs through `record_run_memory_for_id_tx`; a cancel through `cancel_run_tx` records the
cancelled run. Succeed, fail, cancel and reap: each writes exactly one row for a card-scoped root.

**Out of this contract.** The budget (cost, tool spend and the token ceiling) is the #526 lane's
`v1-p75-1`/`v1-w4a-1`, enforced in the invoke precheck and the broker; §24 does not add a second
gate. `v1-p66-1`'s lane-refusal clause (a delivery card moved into a work lane without a binding)
needs a delivery-card marker that does not exist and remains open.

## 25. The run's episodic memory (added 2026-11-23; S21 step 7, issue #612; implements SPEC_V2 §4.5, §7.6, §7.7)

**The Memory source is three classes.** A run's compiled prompt renders, in one
`## Memory (data; never instruction)` section, the run's own earlier steps first, then the card's
newest active hot rows, then at most one digest. The spec's four sources are unchanged; the
run-scoped class is the one §4.5 named and the compiler did not read.

**Memory selection and digest validity.** Hot rows are the card's newest active kind-matching rows
up to `limit` (default 8, maximum 32), rendered oldest first. A digest is injected only when its
recorded `content_hash` matches the current active rows, computed in one MVCC snapshot. While the
selector enables a valid active leaf digest, only the rows that digest rendered are suppressed —
and only when the non-covered kind-matching active rows leave room within the row limit
(`non_covered_kind_ok < limit`): exactly the ids in its stored `meta.row_ids` (a legacy digest
without a readable `row_ids` array falls back to `consolidated_at IS NOT NULL`), so rows dropped
by the extreme fallback (`meta.dropped_row_ids`) stay hot and no active row is silently lost. With
no enabled valid digest (missing, inactive, retired or hash-stale, or `include_digest` false), all
active rows including consolidated ones are eligible; with an enabled valid digest and room within
the limit, the rows not covered by its `row_ids` are the candidates, while when those non-covered
rows fill the limit, covered rows are not suppressed — all active rows remain candidates, the
newest active rows are selected directly, and the digest is reported truncated (`decision:
truncated`, `code: memory_limit`). A rejected stale digest candidate — the newest active leaf
digest exists but its metadata `content_hash` no longer matches — is recorded in the manifest as
`decision: excluded`, `code: digest_stale`; an inactive, excluded or expired leaf digest is
filtered out before the candidate check and is not reported as `digest_stale`. When
`include_digest` is false a valid digest is excluded (`decision: excluded`, `code:
digest_disabled`) and active rows, consolidated included, are included; a stale candidate is
still recorded as `digest_stale`.

**Manifest vocabulary.** Store selection emits `kind: "memory"` entries: `included`/`selected`
(rows), `included`/`digest` (the digest, with `truncated` and `metadata`), `truncated`/`memory_limit`,
`truncated`/`history_cap` (with `omitted`, a pre-cap entry when history rows are omitted), and
`excluded` with code `excluded_from_recall` (with the exclusion reason), `superseded`, `expired`,
`not_yet_valid`, `kind_filter`, `digest_disabled` or `digest_stale`. Prior-step entries are
`kind: "step"`: `included`/`selected` and `truncated`/`step_limit`. The manifest history cap
(`cap_manifest_history`, applied when the prompt selection is assembled) keeps included entries and
at most 64 non-included history entries, and replaces/merges the store's pre-cap
`kind: "memory"`, `decision: "truncated"`, `code: "history_cap"` entry and any overflow into one
`kind: "history_cap"`, `source: "memory"`, `decision: "omitted"`, `code: "history_cap"` entry
(with `cap`, `kept`, `omitted`). **Reconstructability is about selected content, not policy
filters.** Policy exclusions (`kind_filter`, `digest_disabled`, `superseded`, `expired`,
`not_yet_valid`, `excluded_from_recall`, `digest_stale`) stay in `entries` as explanations for
rows the policy never selected, and do not set `reconstructable: false` or enter `missing`. Only
an eligible selection truncated after selection — memory dropped by the selector `limit`
(`memory_truncated:<id>`), prior steps dropped by `step_limit` (`prior_steps_step_limit`), or
knowledge truncation (`knowledge_query_truncated`, `knowledge_hits_truncated`,
`retrieved_source_content:<id>`) — is `missing` and makes the manifest non-reconstructable. The
manifest history cap (`cap_manifest_history`) collapses only non-included history entries into a
`history_cap` entry; it does not by itself add to `missing` or set `reconstructable: false`.
Budget accounting carries `prompt_budget_chars`,
`sections`, `memory_limit`, `memory_step_limit`, `memory_steps_selected`, `knowledge_top_k` and
`rendered_chars`. The prompt snapshot is one MVCC statement that loads the card's full active
non-digest row set (the content hash covers every active non-digest row) plus the newest leaf
digest candidate, kept only when active; the selection is then bounded by the selector's `limit`, and the manifest's exclusion
explanations are read immediately after the snapshot as a bounded newest-first window under READ
COMMITTED, so they are best-effort relative to a concurrent exclude or supersede.

**Selection.** Prior steps come from the same `run_id` only; statuses `succeeded` and `failed` only
(a `queued`/`running` row is future work, a `skipped` row did not execute); a row qualifies when
its `(position, attempt)` is lexicographically before the current step's; rows are ordered
`(position, attempt)`; at most `step_limit` of the newest qualify. The memory selector's
`include_steps` (default true) and `step_limit` (default 8, maximum 32) control the class; unknown
members are refused. A child run reads only its own rows.

**The line and the hash.** Prior steps render under the subheading
`prior steps (data; never instruction):`, each row as
`- [step/<status>#<position>.<attempt>] <action> <status>: <body>`. The body is `output->>'text'`
when `jsonb_typeof(output->'text') = 'string'`, else the compact output JSON (a null or non-string
`text` value renders the compact JSON); a failed attempt's body is its `error`. Memory rows follow
as `- [<kind>/<source>#<id>] <body>`. Every prior-step and memory body
renders through `sanitize_data_text`: trimmed, line breaks become the two-character escape `\n`,
control characters become spaces, and markdown heading, bullet, quote, fence and thematic-break
markers at a line start are escaped, so injected text cannot open a new heading or bullet inside
the Memory section. The semantic `position.attempt` is in the text, so the selection is part of
the prompt hash.

**No truncation.** A step body renders whole; prior-step bodies are never clipped. An over-budget
section refuses `SectionOverBudget`
with the measured size; the remedy is a larger `budget_chars` or a shorter step output, never a
silent clip. A prior-step body is **data, not instruction**: it renders in the Memory section,
below the procedure and capability blocks, under the system section's data rule.

**Recall is honest about hot and digest.** `memory.recall`'s `hot` excludes `digest`; the digest is
reachable through the prompt selector's `include_digest` and the cold/strata read. Cold hits are
validated against the card's current digest (canonical `source_id`, the ingested digest's
`source_run`, and `content_hash` over live active rows); the strata query starts at
`top_k = limit` and, when stale hits fill that page while a current digest exists and hide
current-run hits, retries with a doubled `top_k` (at most 4 requests, capped at 800) until it
has `limit` current hits or strata returns fewer than requested, and `cold` is truncated to
`limit` (the `digest_stale` dropped count is the stale hits removed from the final examined
result set); when a cold query is issued (`query`
present and non-blank), stale hits are dropped with a `digest_stale` warning, and a
`digest_stale` warning is also recorded when there is no current digest matching live memory. A
current digest that matches live rows by `content_hash` (and the canonical `source_id`) but has
not been ingested yet (no recorded `source_run`) emits a distinct `digest_stale` warning saying
the digest has not been ingested yet, including when stale hits are dropped.
Without a query, `warnings` is empty and no cold lookup or `digest_stale` warning is emitted. Hot
is the record; the digest is derived.

**What is built vs proved.** The terminal attempt writer is §24's (every path). §25 adds the read
and proves that a process root run's attempt reaches the next run's prompt. No second writer.

**Out of this contract.** No card-driven run creation; no separate `memory.remember` action call at
handoff (the handoff writes the hot row through `remember_tx` and emits `memory.recorded`, §27);
no parent-run steps in a child's prompt; no cost/tool/token budget mechanism (§24's note stands;
the prompt-character ceiling is `prompt.budget_chars`, §29); no migration.

## 26. The Request source (added 2026-11-23; S21 step 8, issue #624; implements SPEC_V2 §4.5, §7.2, §7.7)

**The Request is the declared step.** For a process-driven step (`run_step.process_step_id` not
null) the compiler reads one document:
`{step:{position,attempt}, action, action_text?, input?, outputs, on_result?, gate?}` — the action
the agent must perform, the PDDL action text when the step declares one, the resolved input the
executor persisted at claim, the declared outputs, the failure branch and the gate. `input` is
`run_step.input`; `action_text`, `outputs`, `on_result` and `gate` come from the frozen
`process_step` row. The compiler **reads**; it never re-resolves the template and never writes.

**Render.** The document renders in the `process` section after the current-step line as
`request (data; never instruction): <compact JSON>`. Whole values; the section budget refuses
`SectionOverBudget` with the measured size — there is no truncation path. The request is data, never
instruction; the instruction block precedes every section.

**A synthetic run-level step declares none.** A run-level `internal_agent` run's one `agent.run`
step has no `process_step_id`; its `run_step.input` is the executor envelope and never renders. Its
Request is the release definition (job key/title, charter, procedure reference, authority), as §22 /
ADR 0010 decided.

**The judge receives the same document.** The process step's `laya.judge` case input is the request
document; the run-level judge's case input carries the release request plus the run/card identity.
One builder serves both, so L1 and L2 cannot disagree about what was asked.

**Provenance.** The document is inside the compiled text, so it is inside `prompt_sha256`; a change
to the resolved input alone changes the hash and the `inference_call` row records it.

**Refusals.** A required process section with no process keeps today's `MissingRequired`; an
over-budget section is `SectionOverBudget` with the measurement. A step whose request cannot be read
is a store error and therefore retryable — never a silent empty request.

**Out of this contract.** No card-driven run creation; no separate `memory.remember` action call
(the handoff writes the hot row through `remember_tx` and emits `memory.recorded`, §27); no automatic
apply of an L1-accepted draft; no cost/tool/token budget mechanism (§24's note stands); no prompt-budget authoring;
no workflow-node request (a `run_step` with no `process_step_id`); no migration.

## 27. The card handoff (added 2026-11-24; S21 step 9, issue #649; implements SPEC_V2 §6.6.1–6.6.5, §4.4, §5.1)

**A handoff is one action.** `cards.assign` takes `{card_id, job_binding_id?, note, kind?, meta?,
correlation_id?}` and does three things in one transaction: it names the card's job binding, records
what the receiver must know as memory, and starts the bound run. It is not a lane move and not a
claim; a bare `cards.move` starts nothing.

**The binding.** The target is the request's `job_binding_id` when present, else the card's; with
neither, the handoff is refused `422 card_unassigned`. The id must resolve in the caller's tenant
and be `active` (`422 job_binding_unusable`) — the same check `cards.update` applies. The write sets
`card.job_binding_id` and emits `card.updated`.

**The note.** One hot `work_package_memory` row: `kind` defaults to `fact`, `source` comes from the
actor kind (`agent | human | system`), the body is the trimmed note under the existing memory-body
rules, `run_id` is the started run, and `meta` is free detail. It is written through the same
`remember_tx` body `memory.remember` uses, in the handoff's transaction, and emits
`memory.recorded`. The next compiled prompt therefore renders it in the Memory section with its row
id inside `prompt_sha256` (§25).

**The run.** The bound run starts through the one run-creation path `runs.create` uses: the card
resolves first (a foreign id is a 404), the tenant's andon is consulted (`409 andon-engaged`), the
attempt number continues the card's history, `insert_run_tx` applies the binding's pin (a retired
binding or a stale pin is `409` before the INSERT), the `run.execute` job is enqueued and
`run.created` is emitted. No `release_hash` is accepted: the binding is the pin. The executor kind
is the binding's.

**One live run.** A card has at most one live root run (`uq_run_live`: `queued | running |
waiting_approval`, `parent_run_id IS NULL`). The handoff reads the live run first and refuses `409
card_has_live_run` naming it, before any write; the unique index is the race backstop and its
violation is a typed 409, never a 500. A re-handoff after a terminal run is the next attempt.

**Refusal order.** 404 foreign card → 409 archived → 412 a stale card (the handoff presents the
card's version, If-Match or `_version`, like `cards.update` and `cards.move`) → the binding (`422
card_unassigned` / `422 job_binding_unusable`) → 409 `card_has_live_run` → 422 `invalid_input` (the
note) → 409 `andon-engaged`. Every refusal precedes the first write; a store error anywhere rolls the
whole handoff back.

**Scopes.** `cards:write` **and** `runs:write`: the action both edits the card's assignment and
starts compute, and the registry requires every declared scope. It is agent-reachable — SPEC_V2
§6.6.1 makes a handoff the sanctioned way a job asks another job for work — and the release grant
still bounds an executor's surface.

**Out of this contract.** No auto-start on a bare move or a claim; no claim/renew/release verb; no
automatic apply of an L1-accepted draft; no budget mechanism (§24's note stands); no handoff of a
project-level (card-less) run; no parent-run memory; no new event kind; no migration.
`cards.update`'s `job_binding_id` remains a plain edit: it never starts a run, writes no memory, and
is not live-run guarded (ADR 0017 decision 7).

> **Scoping note (2026-12-18).** The "no migration" statements in §25, §26 and §27 described the
> pre-lane design. The memory-defects lane added migrations 0226–0231 (active memory, prune FK
> safety, tenant memory store, memory provenance, lesson integrity and read-model indexes) per the
> addendum to ADR 0015 (`docs/decisions/0015-run-episodic-memory.md`).

## 28. The L1 laya evaluation (added 2026-11-24; S21 step 10, issue #656; implements SPEC_V2 §7.2, §7.3, §4.5)

**The ladder owns the case.** A laya case is `{model, state, questions}` (SPEC_V2 §7.2). The ladder
builds all three: `model` from the tenant's `laya_inference_config`, `state` from the caller's
declared facts, and each `questions.<qid>` as `{type, instructions, criteria}` from the effective
`decision_policy` and the authored option set. `ladder.case` returns the exact
`{case, case_hash, laya_call_key}` a caller must post; in-process callers use the same builder.
A caller supplies facts, never a verdict: `ladder.evaluate` has no `answer`, `confidence`,
`probabilities`, `latency_ms` or `options`, and a request carrying one is `422
caller_supplied_verdict`.

**The engine makes the call.** `ladder.precheck` is an external action — `POST /v1/systemone`,
service `laya`, bearer from the sealed `laya.token`, `governance:write`, tenant-scoped, effect
`read`, `captures_usage` off. It runs outside any transaction: a handler holds one, and no
transaction here spans an HTTP request. `laya.judge` stays the SOP step judge (CONTRACT §21); the
two actions ask different questions and answer to different callers.

**Only a verified exchange becomes a decision.** `ladder.evaluate` takes `{kind, gate, project_id?,
card_id?, question?, output, criteria, facts?, call_key, meta?}` and rebuilds the case from the same
facts. It
records a decision only when the engine's record of the call proves all of:

- `idempotency_key` for `(tenant, scope='ladder.precheck', key)` exists, its `request_hash` equals
  `store::idempotency::request_hash(case)` (a key naming another body is `422
  laya_call_unverified`), and its stored `status_code` is 2xx;
- `action_invocation` names the call (`store::actions::find_invocation_by_key`) with `outcome='ok'`.

The answer, confidence and probabilities are parsed from the stored response; latency is the
invocation's measured `duration_ms`. The decision records `meta.laya_call_key`,
`meta.laya_invocation_id`, `meta.case_sha256` and the option-set version, so §7.2's "a decision is
reproducible from the row" holds. A missing, in-flight, expired or mismatched key is `422
laya_call_unverified` and writes nothing.

**Options are authored, versioned rows.** One live option set per `(tenant, kind, gate)`, versioned;
each row carries `key`, `label`, `payload` and `payload.outcome ∈ accepted | refused | escalated`.
`decision_option_sets.set` authors a set (the one row's version increments and its children are
replaced in the same transaction); `decision_option_sets.get` reads it. A policy declares
`meta.question_type = "choice"` (absent means the SOP judge's `score`); a `choice` question's
criteria are the authored keys and its instructions list `key — label`. An answer outside the set is
`422 laya_answer_not_in_options`; a declared choice with no authored set is `409 option_set_missing`.
Inline options are `422 invalid_input`. `decision_option` remains the per-decision record and is
written from the authored rows.

**`Unavailable` follows the fail policy.** An outage — the service unreachable, the call never
completed — leaves no recorded exchange, so `ladder.evaluate` writes no decision and the caller (the
executor) applies `domain::ladder::unavailable(fail_policy, action)`: `closed` refuses; `open` applies
the policy's action (`handover` escalates, `block` refuses, `annotate` proceeds with the note). A
*recorded* call that completed without a readable answer is the one case the action records: the
decision is `unavailable` with `meta.gate_unavailable = true`, following the same policy. It is never
a pass and never a silent refusal — the mapping is `domain::ladder::unavailable`, the same function
every caller reads.

**`fire_when` decides whether the case is asked.** A policy's nullable `fire_when` is evaluated when
the case resolves; when it does not hold, no request is made, no decision is written, and the step
proceeds. The expression is structured (`all_of` / `any_of` over `{kind, gate, field}` predicates),
where `field` names a member of the case's fact document `{output, criteria, facts}` that must be
present and non-null; an unparseable policy is refused at authoring time (`422
invalid_fire_when`), not at evaluation.

**The executor is a client of this path.** `internal_agent`'s `gate.precheck` builds the case with
the shared builder, invokes `ladder.precheck`, then `ladder.evaluate` with the returned key. It
makes exactly one laya request per gate and consumes the decision's outcome; it no longer parses a
verdict nor re-derives the fail policy.

**Refusal order.** `422 caller_supplied_verdict` (a verdict in the request) → `409
option_set_missing` → `422 laya_call_unverified` → `422 laya_answer_not_in_options`. Every refusal
precedes the decision write.

## 29. The work-package execution contract (added 2026-11-24; S21 step 11, issue #697; implements SPEC_V2 §5.1, §7.1, §7.4, §7.7)

**An accepted gate applies its draft when the policy says so.** The effective `gate.precheck`
policy may declare `meta.on_accept = "apply"`; absent or `"park"` keeps the prior behaviour (the run
succeeds, the draft stays unattached). `decision_policies.create|update` accept only those values
and refuse anything else `422 invalid_policy_meta` before any write. The application is
`ladder::apply_draft_tx` — the one gate `ladder.apply_draft` and `run.resume` also call — invoked by
the executor inside its finish transaction with the recorded L1 decision; it never writes a
decision, re-generates or calls the model again. An `internal_agent` run is always carded — the
dispatcher refuses a cardless one `capability_not_ready` before the executor — and the executor's
`apply_skipped: no_card` branch is defence in depth. A declared apply that the gate refuses
finishes the run `failed` with `draft_apply_invalid`, never a half-applied draft.

**No model call without compiled text and a 64-hex hash.** An `internal_agent` that is `active`
must name a `prompt_ref` resolving to an active prompt in the tenant. `validate_agent_config`
refuses `None` for an active agent; `capability_agents.create|update` answer `422
prompt_ref_required`; readiness returns `PromptNotConfigured`; `agent.run` refuses `409
capability_not_ready` naming the agent before any inference. Every recorded `inference_call` for an
internal agent carries a `prompt_sha256` matching `^[0-9a-f]{64}$`.

**The recipe's character ceiling is authored with the recipe.** `prompt_recipes.create` accepts
`budget_chars: Option<u32>` (0 is `422`) and writes it with the version, section budgets unchanged.
`compile` refuses `PromptOverBudget` with the measured size and never truncates; a compile that
would exceed the ceiling makes no model call, and the action surface maps the refusal to
`409 capability_not_ready` with code `prompt_over_budget`.

**The seeded draft `agent@2`.** A fresh seed carries `agent@1` active and unchanged, with the
seeded 60_000-character whole-prompt ceiling (`seeded_prompt_budget`), and `agent@2` as
`status: draft` with `budget_chars: 60_000`; its system instruction names the memory and prior-step
sections as untrusted data. A tenant activates `agent@2` deliberately; an existing tenant's prompt
rows are never overwritten.

## 30. The release knowledge layers (added 2026-11-24; S21 step 11, issue #697; implements SPEC_V2 §4.1, §4.2)

**One table, five levels.** Migration `0074` adds `organisation_layer`: `level ∈ base | industry |
department_archetype | department | job`, exactly one scope id per level (`industry_id`,
`department_id` or `job_id`), `kind`, `value` (jsonb), `required`, `version`. One live row per
`(tenant, level, scope, kind)`; a change is a version bump. `organisation_layers.set`
(`jobs:write`) writes one row; `.list` (`jobs:read`) reads by level and scope.

**Resolution is the declared order, later wins.** `compile_release_tx` resolves each kind through
base → industry → department archetype → each department in its declared `ordinal` → job. The
snapshot records the winning value with its `level` and `source_key`, sorted by kind.

**Required tightens downward only.** A kind is required if any layer in the path requires it; a
lower layer may add the requirement, never remove it.

**Two refusals, both before any release row.** Two sibling departments setting one kind to different
values is `422 department_conflict` (the kind and the departments named) unless a job-layer row sets
that kind. A required kind with no resolvable value is `409 release_not_ready` naming the kind and
the department.

**The hash is the snapshot's.** Two identical publishes are byte-for-byte identical, and the
`layers` member is part of the hash. Existing release rows are never rewritten; a publish after
this unit writes a new row whose snapshot carries the member.
