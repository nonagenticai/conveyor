# Authenticated browser capture with a 2FA OTP prompt

**Owner requirement, 2026-12-10:** "real websites with real authentication (even 2-factor so it
might have to ask the tenant-user for the otp code)".

**Unit:** conveyor#2109 (`media: browser capture and walkthrough`), tranche 15. The issue still
carries `status:blocked` from the deferred merqi programme; the owner's live direction of
2026-12-10 explicitly prioritises the w2v content work, so this slice proceeds under that
direction. Nothing in the issue body is re-labelled by this document.

**Baseline:** `origin/main@75fd451eef`.

Two facts hold the whole design together, and both already exist on `main`:

1. **Per-request sealed credentials already reach the browser.** `media.record_browser` seals a
   Playwright `storageState` payload in the tenant secret store under a generated
   `media.session.<uuid>` name (`crates/actions/src/media.rs:81-83,1649-1659`), the job carries
   only that name plus the work-directory path (`crates/actions/src/media.rs:1210-1214`), the byte
   route opens and **deletes** the secret as the pod materialises `inputs/session.storage-state.json`
   (`crates/api/src/job_routes.rs:259-297`), and the executor reads, validates and deletes that file
   before the first frame (`apps/media/src/browser/record.rs:442-457,568-589`). The same mechanism
   carries a username/password login document in slice 1 — no new secret class.
2. **The human-ask primitive already exists.** `approvals.request` opens a gate with
   `requires_answer: true`; the decision writer refuses an empty note and keeps the answer
   (`crates/actions/src/control/approvals.rs:452-700`; `crates/actions/tests/approval_answer.rs`).
   The walk Approvals screen renders and decides it (`apps/walk/src/destinations/approvals.js:92-104`),
   the MCP task surface renders it as an elicitation whose schema *requires* `answer`
   (`crates/actions/src/mcp/tasks.rs:144-204`), and the walk-game inbox already branches on
   `requires_answer` (`crates/walk-game/src/shell/inbox.rs:512`). An OTP prompt is this gate with a
   question, not a second approval system.

## 1. The flow

```
tenant user                media.record_browser            record pod (Chrome)             approvals
    |  url + login{...}             |                              |                             |
    |-----------------------------> |  seal login -> media.login.<uuid>, params.login_secret    |
    |                               |  enqueue job (params: login, login_secret)                |
    |                               |------------------------------> | materialise inputs/login.json
    |                               |                              | [slice 1] CDP: navigate, fill
    |                               |                              |   username/password, submit, verify
    |                               |                              | [slice 2] detect OTP challenge
    |                               |                              | progress{capability: awaiting_otp}
    |                               |                              |      |                      |
    |                               |  composer sees progress -----|------|--------------------> |
    |                               |  approvals.request(requires_answer, expires_at) ---------- |
    |  "enter the 6-digit code" <---|----------------------------------------------------------|
    |  approvals.decide(note="123456") -------------------------------------------------------->
    |                               |  seal answer -> media.otp.<uuid> (params.otp_secret)      |
    |                               |                              | poll inputs/otp.json <-----|
    |                               |                              | fill OTP, submit, verify   |
    |                               |                              | capture frames, encode mp4 |
    |  document_id <----------------| <----------------------------| result                     |
```

Slice 1 (implemented here) is the password-login leg, sealed exactly like the session. Slice 2 adds
the `awaiting_otp` progress state, the OTP secret pair and the executor's OTP steps. Slice 3 adds the
composer's gate handling for `produce.walkthrough`.

## 2. Design decisions

### Q1 — How the tenant's login material reaches the recorder

**Options.**

- *(a) Long-lived tenant credential* — reuse the `service_endpoint` model: store
  `<service>.token`, resolve it inside the action with `bearer_tx` and send it
  (`crates/actions/src/service_endpoint/mod.rs:296-380`, `crates/actions/src/studio/providers.rs`
  on the M5V branch: `destination_tx`/`bearer_tx`). Pro: reusable across runs, rotated by an
  ordinary action. Con: the secret store has no expiry and no route reveals a value
  (`crates/actions/src/media.rs:76-81`), so a site password would live forever and be usable by any
  later run of every workflow — a much larger blast radius than one recording, and the OTP code
  would still need a separate one-shot channel.
- *(b) Per-request sealed job secret* — the pattern `session` already proves: seal at enqueue, hand
  the pod a file, delete on first read. Pro: the material is valid for exactly one job, is deleted
  when the pod materialises it, never enters params/logs (redacted `Debug`,
  `#[serde(skip_serializing)]` — `crates/actions/src/media.rs:1124-1126,1153-1169`), and rides the
  same byte route (`crates/api/src/job_routes.rs:259-297`) and runner materialisation
  (`apps/media/src/common/runner.rs:213-231,469-479`). Con: the caller supplies the credentials per
  request; a tenant that wants reuse must repeat them (acceptable: the owner's flow is a person
  driving *their own* login for one capture, not a machine reusing a password).

**Decision: (b).** Same shape as `session`: a `login` object (username, password, selectors) sealed
under `media.login.<uuid>` with the existing `job` scope, delivered as `inputs/login.json`, deleted
on read. A stored storage-state session stays the first choice when the site allows one; interactive
login is the fallback for sites whose cookies cannot be exported.

### Q2 — How the browser survives the wait for a human code

**Options.**

- *(a) One long-lived job that polls for the submitted code.* The pod keeps the live login page open;
  a person's answer arrives through the gate and is materialised into the pod's work directory.
- *(b) Split into pre-login/post-login jobs handing off via a stored browser storage-state.* The
  first job logs in up to the OTP prompt and exports the browser state; the second applies it and
  submits the code.

**Decision: (a).** The reason is what a `storageState` actually contains: cookies and localStorage
only. This port already refuses `origins` because localStorage cannot be seeded without navigating
(`apps/media/src/browser/record.rs:609-623`), and the byte route serves the session secret exactly
once (`crates/api/src/job_routes.rs:271-276`). A half-finished OTP challenge is server-side state
tied to the live page (pending navigation, CSRF token, challenge cookie) — exporting and re-applying
it in a second browser is best-effort and silently wrong when it fails. Holding the browser is exact:
the challenge that the code answers is still on screen. The cost is a Chrome pod idling while a
person answers; it is bounded. A runner job's default wall clock is 900 s
(`apps/server/src/runner_dispatch.rs:54-62`) and the action will cap the OTP wait (`otp_wait_ms`)
strictly inside it, so a person who never answers fails the job typed rather than wedging it.

How the pause is observed inside the existing primitives:

- The pod posts `{"capability": "awaiting_otp", ...}` through `PUT /api/jobs/{id}/progress`
  (`crates/api/src/job_routes.rs:303-330`), which writes `runner_run.progress`
  (`crates/store/src/runner.rs:32-46,247-270`). The worker's dispatch loop already treats a pod that
  has not reported as a continuation of the same attempt (`crates/store/src/jobs.rs:469-505`;
  `apps/server/src/runner_dispatch.rs:1-18`), so no job status changes.
- The composer (`produce.walkthrough`) reads `runner_run.progress` through `store::runner::latest`
  in its existing poll loop (`crates/actions/src/produce/walkthrough.rs:830-874`), opens the gate,
  and seals the answer into the OTP secret name it reads from `runner_run.instruction.params`.
- The pod's late read is the only new transport: the runner polls
  `GET /api/jobs/{id}/inputs/otp.json` (the same route, the same serve-and-delete) until the secret
  appears or `otp_wait_ms` expires. The capability never talks to conveyor directly — `Config`
  carries only work/out directories (`apps/media/src/common/config.rs:10-18`), and that stays true.

### Q3 — Where the tenant user sees "enter the code for this run"

**Decision: the existing approval gate with a typed answer, rendered by the existing screens.**

- The gate is opened by the composer with `approvals.request`
  (`crates/actions/src/control/approvals.rs:452-700`; input shape
  `crates/actions/src/control/views.rs:372-430`): `gate: "media.record_browser"`, a kind, a
  `description` naming the site host (never the username or password), `requires_answer: true`,
  `expires_at` a few minutes out, and a parent (`project_id` or `card_id` — see the gap below).
- The person answers on the **Approvals screen**, by the ordinary `approvals.decide` sheet
  (`apps/walk/src/destinations/approvals.js:92-104,146-166`) with the code in the decision note; or
  from an MCP client, where the same gate is an elicitation that requires `answer`
  (`crates/actions/src/mcp/tasks.rs:144-204`); or in the walk-game inbox
  (`crates/walk-game/src/shell/inbox.rs:512`).
- The decision writer enforces the answer: an approve with an empty note on a `requires_answer`
  gate is a 422 (`crates/actions/tests/approval_answer.rs:89-100`), and the note is the answer.

**Known gap, named rather than papered over.** The composer has no `run_id` in `HandlerCtx`
(`crates/actions/src/invoke.rs`, `HandlerCtx` fields — no run member), so the gate cannot bind to
the workflow run it belongs to. Slice 3 therefore requires the caller of the walkthrough (or its
blueprint phase input) to name `project_id`/`card_id` when an OTP login is declared, and refuses the
input otherwise. Binding by run id is a systemic change to `InvokeRequest` (every call site) and is
deliberately out of scope for this unit; it is recorded as the follow-up that would remove the
explicit parent.

## 3. Deltas (file:line)

### Slice 1 — password login, sealed and applied (implemented)

| File | Delta |
|---|---|
| `crates/actions/src/media.rs:67-83` | `LOGIN_DOCUMENT = "login.json"`, `LOGIN_SECRET_PREFIX = "media.login."`. |
| `crates/actions/src/media.rs:1107-1170` | `RecordBrowserIn.login: Option<Value>` — secret-marked (`x-secret`), `skip_serializing`, redacted `Debug`. |
| `crates/actions/src/media.rs:1172-1216` | `params()` validates the login object and rewrites it to `login: "inputs/login.json"`; the documents map may not claim the reserved name (mirror of `SESSION_DOCUMENT`, `:1633-1645`). |
| `crates/actions/src/media.rs:1617-1661` | `media_record_browser` seals the login under the generated name and puts only `login_secret` in the job. |
| `crates/api/src/job_routes.rs:216-297` | The serve-and-delete arm recognises the `(login, login_secret)` pair alongside `(session, session_secret)`; the pair is the declaration (same rule as `session_input`). |
| `apps/media/src/common/runner.rs:210-231,757-769` | The runner materialises every declared secret pair before dispatch (session, login), in a fixed order. |
| `apps/media/src/browser/cdp.rs` | A public bounded `wait_for(selector, timeout)` and `current_url()`, so a flow can wait for the login form and the post-login page without re-implementing `Runtime.evaluate`. |
| `apps/media/src/browser/record.rs:91-116,313-438,536-716,825-840` | New `login` capability codes; `Plan.login`; `login_document()` (read, delete, strict-shape validate); `Login::apply()` runs one CDP session (navigate → wait form → fill username/password → submit → wait success selector or URL change → close cleanly) on the same profile the frame launches share; the profile guard covers login as well as session; the result reports `login: {"applied": true}` only. |
| `crates/actions/tests/browser_auth.rs` | `@verify=M5A-BC-7.1` — the login is sealed under `media.login.*`, the job carries no username/password, the secret is `job`-scoped and consumed exactly once, and no document row exists. |

Generated artefacts a schema change always touches (the issue contract names them): `served-spec.lock.json`
(`cargo run -q -p conveyor-server -- --print-openapi --write-lock`) and
`docs/design/data/actions.json` (`conveyor admin actions dump --json --out …`). No action is added or
renamed, so the action count and the registry mirrors are unchanged.

### Slice 2 — the OTP pause

| File | Delta |
|---|---|
| `crates/actions/src/media.rs` | `login.otp: {otp_selector, submit_selector?, wait_ms}`; the action reserves `OTP_DOCUMENT = "otp.json"` and a uuid `otp_secret` **name** at enqueue (no row yet) and declares the pair in params; `wait_ms` capped inside the job's wall clock. |
| `crates/api/src/job_routes.rs` | Third reserved pair served by the same arm; nothing exists until the composer seals the answer, so the first polls are the ordinary 404. |
| `apps/media/src/common/runner.rs` | `fetch_secret_when_ready(name, path, deadline)`: polls the existing input route (1 s cadence) and writes the file atomically; bounded by the instruction deadline. |
| `apps/media/src/browser/record.rs` | After the password submit: wait for `otp_selector`, post `progress{"capability":"awaiting_otp"}`, poll for `inputs/otp.json`, fill + submit, wait for the success page; typed codes `otp_timeout`, `otp_refused`. The code is read from the file and never echoed into progress or the result. |
| `crates/actions/tests/browser_auth.rs` | `@verify=M5A-BC-7.2` — params declare the OTP pair; no code is in the job; the OTP secret is served once. |

### Slice 3 — the ask and the composer (implemented)

| File | Delta |
|---|---|
| `crates/actions/src/produce/walkthrough.rs` | `WalkthroughIn.login` (secret-marked, redacted) forwarded to `media.record_browser`; `WalkthroughIn.gate: {project_id | card_id}` required when the login declares OTP. |
| `crates/actions/src/produce/walkthrough.rs` | The record poll reads `runner_run.progress`; on `awaiting_otp` it opens the gate once per attempt, polls the approval to `approved`/`rejected`/`expired`, seals the answer with `store::secret::create_secret_tx` under the job's `otp_secret` name, and continues; a rejection or expiry is the step's typed failure (`walkthrough-otp-refused` / `-expired`). The code never enters a log line, an error or the result. |
| `crates/actions/tests/walkthrough_chain.rs` | `@verify=M5A-BC-7.3` — the chain pauses once, a person answers, the recording completes and the gate is recorded once. |
| `apps/walk/src/destinations/approvals.js` | No code change: the decide sheet already posts `note`; the OTP gate is a `requires_answer` gate. The API-level test covers the answer; the screen is unchanged. |

## 4. Security notes

**Credential handling.** The login document is sealed at rest (the secret table stores ciphertext;
`crates/actions/tests/browser_auth.rs:159-171` proves the same for session) and is served once then
deleted (`crates/api/src/job_routes.rs:271-276`). It never enters the job payload, a document row, a
log line or the result: params carry the file path and the secret name only; `Debug` prints
`[redacted]`; the result reports `{"applied": true}`. The Chrome profile that now holds the
authenticated cookies is deleted when `record` returns, success or failure
(`apps/media/src/browser/record.rs:180-189,825-840`) — with login, that guard must cover the login
profile too (slice 1 does this). A wrong password or an unreachable form is a typed refusal naming
the step, never a silent unauthenticated recording.

**Code expiry.** The OTP is valuable for seconds. The gate is opened with a short `expires_at`
(`ApprovalRequestIn.expires_at`, `crates/actions/src/control/views.rs:428-430`; the expiry job
resolves it), and `otp_wait_ms` is capped inside the job's 900 s default wall clock
(`apps/server/src/runner_dispatch.rs:54-62`). A gate that expires is the pod's `otp_timeout`, not a
wait forever.

**Single use.** The OTP secret is serve-and-delete, so a code cannot be read twice by the pod; the
approval gate is decided once (quorum count, status-guarded writer — `approvals.decide` takes no
`If-Match` because the second decision is a 409 from the unique index,
`crates/actions/src/control/approvals.rs:47-52`). **Residual risk, documented:** the answer is
persisted as the decision note (that is the primitive's contract,
`crates/actions/src/mcp/tasks.rs:164-172`), so an expired code remains in the audit row. The code is
dead at the site by then and is not a reusable credential; if the owner wants the note redacted after
consumption that is a follow-up on `approvals.decide`, deliberately not smuggled into this unit.

**Egress and a tool that exits without its work.** The owner's grant is public web capture:
`allow_network: true` admits a public `http(s)` target; a private, loopback, link-local or
metadata target is refused (`egress_denied`) unless the request also carries
`allow_private_network: true` (the in-estate/test spelling), and the metadata endpoints are
refused with either flag. A URL carrying embedded credentials is refused as well. Measured
2026-12-10: a failed navigation makes Chromium exit 0 without a frame; the executor now reports
that as a **Permanent** failure carrying the browser's tail, so the runner does not retry a
deterministic failure.

**Authorisation.** Opening the gate needs `approvals:write`; deciding it needs the same scope plus
the requester/executor exclusion (`store::approval::record_decision_tx` — the same writer every
decision path uses). The person who can answer is the person holding the second factor; conveyor
does not try to verify that, it records who answered. The description names the site host and the
job, never the username.

**Tenant isolation.** Secrets are per-tenant and the byte route is fenced by the job token, the
token's attempt and the live-attempt check (`crates/api/src/job_routes.rs:15-30,174-181`); a token
from another job cannot read the secret because the pair is declared in *this* job's instruction.

## 5. Slices and their proof

| Slice | Scope | Acceptance |
|---|---|---|
| 1 (this branch) | login contract + sealing + executor password login + generated artefacts | `crates/actions/tests/browser_auth.rs::records_with_a_sealed_login` (`@verify=M5A-BC-7.1`) green; `apps/media/src/browser/record.rs` unit tests for the login document; `--check-lock` clean |
| 2 | OTP pause: progress state, late secret, executor OTP steps | `browser_auth.rs::an_otp_gate_is_served_once` (`@verify=M5A-BC-7.2`); executor unit test with a served OTP document |
| 3 (implemented) | composer gate: `login` forwarding, gate parent, answer sealing | `walkthrough_chain.rs` pause/answer/resume (`@verify=M5A-BC-7.3`) |
| 4 (local e2e implemented; live NOT-RUN) | real-Chrome end to end: a two-shot shot list whose pages are gated by a sealed session cookie | `apps/media/tests/browser_e2e.rs` (`@verify=M5A-BC-6.1`), skipped when Chrome or ffmpeg is absent, recorded as skipped. **Live authenticated site: NOT-RUN** — exact blockers: the public-egress rule for `conveyor-jobs` is granted (owner 2026-12-10) but the gitops manifest is not deployed; no real tenant site credentials/2FA are held by this session; the deployed image predates this branch. |

**Deliberately out of scope:** a second browser service; a wall-clock screencast; storing long-lived
site passwords in `service_endpoint`; threading `run_id` through the invocation context; redacting
the decision note after an OTP is consumed.
