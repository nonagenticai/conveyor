# Gemba Walk — the staffing contract decision record (HR desk)

Status: decision record, 2026-12-25 (conveyor#3681). Gap row:
`HR staffing` in [the Bevy reference-gap note](../plans/inception/GEMBA-WALK/bevy-game-reference-gaps.md)
(Operating walls and workstation workflows). Spec context:
[`GEMBA-WALK-SPEC.md`](GEMBA-WALK-SPEC.md) §3 (roles and authority), §4.1 (Tactical 1 Staff) and
§9. Inventory context:
[`11-backend-feature-inventory.md`](../plans/inception/GEMBA-WALK/11-backend-feature-inventory.md)
§2 (Roles and hiring — PARTIAL) and §7 U4 (Hire and seat re-binding).

This record fixes the **options**, the **authority boundary** and the **decision state** for the
HR desk and in-world desk creation. It records nothing as built: no code, action, schema,
migration, route or cluster change is made by this unit. The owner decision is **pending** (§4);
until it is recorded the honest-gate default of Option C is what the HR desk renders.

## 1. The measured partial state

Measured 2026-12-25 on `main@9881ea20ab` against the action registry
(`docs/design/data/actions.json`, 1,413 actions) and `crates/actions/src`:

| Family | Actions (verified in `crates/actions/src`) | Scope | What it does today |
|---|---|---|---|
| `positions.*` | `positions.list`, `positions.get`, `positions.create`, `positions.update`, `positions.close`, `positions.chart`, `positions.chain`, `positions.escalate_for`, `positions.delegate`, `positions.revoke_delegation` (`positions.rs`) | `organisation:read` / `organisation:write` | The seat itself: scope, optional job, command edge, holder and executor binding. `positions.create` accepts `binding_id` and `holder_user_id`; `positions.update` accepts `id`, `version`, `title?`, `status?`, `meta?`, `holder_user_id?` (set only) and `parent_position_id?` — **no `binding_id`**, so an agent executor binding can only be set at `positions.create` (the inventory §2 row records the same gap). |
| `job_catalogue.*` | `job_catalogue.list`, `job_catalogue.get`, `job_catalogue.create`, `job_catalogue.update`, `job_catalogue.retire` (`organisation.rs`) | `organisation:read` / `organisation:write` | Defines a job (key, industry, title, draft anatomy, department placement) — the definition of the role, not a hiring case. |
| `job_releases.*` | `job_releases.publish`, `job_releases.list`, `job_releases.withdraw`, `job_releases.retire`, `job_releases.preview_conflicts` (`organisation.rs`) | `organisation:read` / `organisation:write` | Compiles and publishes a job's current definition as an immutable release; withdraws or retires one. |
| `job_bindings.*` | `job_bindings.create`, `job_bindings.get`, `job_bindings.list`, `job_bindings.resolve`, `job_bindings.retire` (`organisation.rs`) | `organisation:read` / `organisation:write` | Pins one release to one executor (`procedure` or `internal_agent`). A binding is never born live: `create` with `active` is refused `409 job_binding_approval_required`; only an approved decision flips it active. |
| `jobs.*` | `jobs.create`, `jobs.update`, `jobs.release`, `jobs.retire` (`organisation.rs:2161-2226`), and `jobs.list` (`handlers.rs:678`), `jobs.get` (`handlers.rs:731`), `jobs.retry` (`handlers.rs:797`) | `organisation:write` (the four write verbs); `jobs:read` (`list`, `get`) / `jobs:write` (`retry`) | Legacy job rows and their release/retire/retry verbs. |
| `members.*` | `members.list` (`handlers.rs:471`), `members.set_role` (`handlers.rs:512`), and `members.remove` (`rbac.rs:437`) | `members:read` (`list`) / `members:write` (`set_role`, `remove`) | The tenant's members and their tenant role (`admin | member | viewer` on invite; `members.set_role`), and removal (`members.remove`). |
| `invites.*` | `invites.create`, `invites.list`, `invites.revoke` (`rbac.rs`) | `members:write` | Invite an email address to the tenant with `{email, role}` — tenant membership only, not a seat or job decision. |
| `research.*` | `research.repo_snapshot`, `research.repo_read`, `research.book_query`, `research.media_search`, `research.media_transcript`, `research.papers_search`, `research.web_capture`, `research.artifact_lookup` (`integrations/research_evidence.rs`) | evidence tools | Evidence retrieval tools; none is attached to a staffing case, candidate or position. |

**Absent:** the registry carries no `candidates.*`, `staffing.*` or `staffing_case` action, no
candidate-review record and no action whose name carries staff, hire, recruit or candidate (the
single `interview` match is `book.interview_event`, an appointment-booking action unrelated to
hiring). A `git grep -n 'staffing-case' origin/main -- docs crates` returns one match only: the
gap note row itself (`docs/plans/inception/GEMBA-WALK/bevy-game-reference-gaps.md:554`); the
mock's sheet says "HR staffing case" (`docs/design/game.js:1205`), not `staffing-case`. The
inventory §2 row "Roles and hiring" records
the family as **PARTIAL**: the human holder change exists (`positions.update.holder_user_id`)
and the agent executor binding has no update field; §7 U4 ("Hire and seat re-binding") records
the HR research-to-define-to-hire flow as unbuilt.

The mock (`docs/design/game.js`, `game.js:1204-1205`, `game.js:1317-1319`) walks a local,
IndexedDB-only flow: **Research a role** opens a staffing case (`case 'hire'`, `game.js:1317`)
with the form keys `title`, `dept` (labelled Department), `floor` (labelled Home floor),
`zone`, `need` and `mandate`, status `Proposed` (the sheet keeps the chosen floor index as
`level`); an HR position records the research finding (`case 'research'`, `game.js:1318`,
status `Researched`, refused unless the actor's room is the HR department); then **Approve and
hire agent** (`case 'acquire'`, `game.js:1319`) records the agent name and rationale (status
`Hired`) and attaches the agent to a configured position so a staffed desk appears in the
building. None of that persistence exists on the server.

## 2. The options

### Option A — a new staffing-case and candidate lifecycle contract

New tables and actions: `staffing_cases.*` (`create`, `get`, `list`, `record_research`,
`decide`, `hire`, `cancel`), `staffing_candidates.*` (`list`, `review`, `accept`, `reject`)
and a candidate-review history, with a `staffing_case` approval policy and an SSE topic.

- **Reads:** `staffing_cases.list`, `staffing_cases.get`, `staffing_candidates.list`,
  `positions.list`, `positions.get`, `job_catalogue.list`, `job_releases.list`,
  `job_bindings.list`, `members.list`, `approvals.list`.
- **Writes:** `staffing_cases.create` (request: title, department, floor/zone, need, mandate),
  `staffing_cases.record_research` (finding), `staffing_candidates.review` (recommend/reject
  with rationale), `staffing_cases.decide` (approval-gated decision), `staffing_cases.hire`
  (creates or binds the seat), plus `job_catalogue.create`, `job_releases.publish`,
  `positions.create` / `positions.update` and `job_bindings.create` for the resulting role and
  seat, and `invites.create` / `members.set_role` only when a human is hired.
- **Cost:** a new schema (tables, RLS, migrations), a new action surface and permissions, new
  streams, screens and tests; it duplicates much of what `positions.*`, `job_bindings.*` and
  `approvals.*` already store. **Benefit:** a first-class persisted case, candidate history and
  audit trail.

### Option B — a thin case over the existing `positions.*`, `job_releases.*` and `invites.*` actions (recommended)

No new lifecycle tables for the base flow: the HR desk is a client composition over the
existing records, optionally plus one approval-gated candidate-review record if the owner
approves one.

- **Reads:** `positions.list`, `positions.get`, `positions.chart`, `job_catalogue.list`,
  `job_catalogue.get`, `job_releases.list`, `job_bindings.list`, `job_bindings.get`,
  `members.list`, `invites.list`, `approvals.list`; evidence from the `research.*` tools
  (`research.repo_snapshot`, `research.repo_read`, `research.book_query`,
  `research.media_search`, `research.media_transcript`, `research.papers_search`,
  `research.web_capture`, `research.artifact_lookup`).
- **Writes:** `research.*` (evidence capture), `job_catalogue.create` / `job_catalogue.update`
  (define the role), `job_releases.publish` (publish the release), `positions.create` (with
  `holder_user_id` and/or `binding_id`; the binding is created with `job_bindings.create`, born
  `draft` and activated only by an approved decision) / `positions.update` (`holder_user_id`,
  `title`, `status`, `meta` — not `binding_id`) / `positions.close`, and `invites.create` /
  `members.set_role` only when a human member is hired. If the owner approves one new record,
  it is a single approval-gated candidate-review action gated on the existing approval path,
  not a new lifecycle family.
- **Gap:** there is no persisted case narrative (need, mandate, research finding) or candidate
  list without the optional record; the desk reads the seat, job, release, binding and member
  records and records the decision through the existing approval gate.

### Option C — no new contract; the HR desk is an honest gate

The HR desk rises from the existing organisation reads only and renders the honest gate naming
this record and the missing staffing-case lifecycle; every write stays on the existing
organisation, jobs and settings screens.

- **Reads:** `positions.list`, `positions.chart`, `job_catalogue.list`, `job_releases.list`,
  `job_bindings.list`, `members.list`, `invites.list` (each only when the manifest grants it).
- **Writes:** none at the desk. Assuming the HR role draws no write control; a missing grant
  draws no control at all.
- **Cost:** the mock's research → candidate review → acquisition flow is not offered in the game
  until the owner adopts Option A or B; the gap row stays open with a fixed decision point.

## 3. The authority boundary

The record restates and applies `GEMBA-WALK-SPEC.md` §3:

- **A player assumes a role; a role is a view preset, not a privilege.** Assuming the HR (or any
  other) role selects the avatar's title, default floor and emphasis. **It never changes a
  permission:** the server's manifest, scopes and refusal are the only authority. A control
  whose action is absent from the manifest is not rendered.
- **A player who may assume a role or view an HR desk never gains hiring authority by assuming
  it.** Hiring authority is the principal's tenant configuration grant, never the assumed role:
  `organisation:write` for `positions.*`, `job_catalogue.*`, `job_releases.*` and
  `job_bindings.*`; `members:write` for `invites.*`, `members.set_role` and `members.remove`.
  A binding is never born live — `job_bindings.create` with `active` is refused
  `409 job_binding_approval_required`, and only an approved decision flips it active. The mock's
  "Approve and hire agent" button maps to an approval-gated write by an authorised principal,
  never to a client-side approval or a role switch.
- The game never infers a position, signs for a user or pre-selects an approval: it presents
  the server's gate and the signed-in principal's own choice; a refusal is shown verbatim and a
  missing action draws no control (the deny-never-fake rule).

## 4. The owner decision

| Field | Value |
|---|---|
| Decision | **pending** — recorded as pending 2026-12-25; a Claude session does not sign as owner |
| Decided by | owner (pending) |
| Date | — |
| Default until decided | **Option C — the HR desk is an honest gate**: it renders the existing organisation reads and the honest gate naming this record; no staffing-case UI, candidate action or table is built |
| Recommendation | **Option B — the thin case over `positions.*`, `job_releases.*`, `job_bindings.*` and `invites.*`**, adding only one approval-gated candidate-review record if the owner approves one; Option A only if the owner requires a full persisted candidate lifecycle |

Open questions for the owner (from conveyor#3681):

1. Is a new staffing-case/candidate lifecycle contract needed (Option A), or a thin case over
   the existing position, job-release, binding and invite actions (Option B)? Default: Option B.
2. Which authority may acquire or bind a seat? Recommended: the tenant configuration grants
   above, with role assumption never changing permissions and every executor binding activated
   only through an approved decision.

When the owner decides, this section records the decision, the deciding owner and the date
above, and the unit that implements the HR desk references the decided option by name.

## 5. What this record does not change

- No code, action, schema, migration, route, policy or cluster change: the existing position,
  job-catalogue, job-release, job-binding and invite authority rules stay exactly as they are.
- `presence.list` and `docs/design/GEMBA-WALK-PRESENCE.md` (run presence) are untouched; the
  adjacent contract records for player presence and the Strategy wall are separate units.
- Live tenant data and physical devices remain unverified while the local API returns 502.

## 6. Related

- Gap row: [Bevy reference-gap note](../plans/inception/GEMBA-WALK/bevy-game-reference-gaps.md)
  (`HR staffing`).
- Specification: [`GEMBA-WALK-SPEC.md`](GEMBA-WALK-SPEC.md) §3, §4.1, §9.
- Inventory: [`11-backend-feature-inventory.md`](../plans/inception/GEMBA-WALK/11-backend-feature-inventory.md)
  §2 (Roles and hiring), §7 U4.
- Mock flow: [`game.js`](game.js) (staffing case, research finding, approve and hire).
- Registry: [`actions.json`](../design/data/actions.json) (1,413 actions, no staffing-case or
  candidate family).
- Issue: conveyor#3681 (this unit, sub-issue of rollup #1288).
