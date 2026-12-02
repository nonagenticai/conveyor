# The game UI's backend feature inventory

Status: Complete · Date: 2026-12-02 · Baseline: `main@1dac617568b666ad31da085f03c4b841bf7a57bf`
Owner direction: 2026-12-01 (the nine-floor building; two permanent clients) · Issue: #1223
Record: `docs/plans/GEMBA-WALK.md` §9 · `docs/design/GEMBA-WALK-SPEC.md` §2–§5

The nine-floor game UI is a client of the existing contract. This inventory tests that claim: for
each capability the vision names, it records the surface the capability needs, whether the server
already serves it, and — where it does not — the owning unit. The registry is the 658-name
`docs/design/data/actions.json` at the baseline; a read that exists as a literal `GET` counts the
same as an action, and the plan's honest gate is the fallback for anything absent.

## 1. How this was measured

- The registry: `docs/design/data/actions.json` (`.actions`, 658 names) at the baseline. Every
  present row cites its action names; every ABSENT row carries the scan that returned no name.
- The source of each family: the module header and the `#[crate::action]` attributes under
  `crates/actions/src/**`; the effect, kind, scope and tenancy quoted here are the attribute's.
- A capability is PRESENT only when the server serves it today; PARTIAL names both the present
  surface and the missing piece; NO NEW SURFACE means the client derives it from an existing read
  or the frozen census.

## 2. Capability matrix

| Capability | Required surface | Verdict | Registry citations | Evidence |
|---|---|---|---|---|
| Strategy (BMC/OM/GTM) | artefacts (documents or architecture artefacts) plus reads and writes | ABSENT | — | a case-insensitive match for strateg, business, market, canvas, operating over the 658 names returns 0 of 658; SPEC_V2 §10.5.1's table names the Business Model Canvas as an ArchiMate viewpoint only, and no slice plan owns it |
| Cluster intelligence (B-2) | cluster runtime reads | PRESENT | `ops.pods`, `ops.deployments`, `ops.events`, `ops.logs`, `ops.flux_status`, `ops.ci_status` | the T7 read family table at `crates/actions/src/ops/mod.rs`; the four gated writes (`ops.restart`, `ops.scale`, `ops.rollback`, `ops.flag_flip`) are the same family |
| Hardware and OS intelligence (B-3) | host and OS status, logs and metric reads | PARTIAL | `ops.host_status`, `ops.host_logs`, `ops.host_restart_unit` | `crates/actions/src/ops/host.rs` (T7, #172) reaches a bare-metal host through its fixed-verb agent; no CPU, memory, disk or OS-metric read is in the registry |
| Andon | engage and release writes plus an event stream | PRESENT | `andon.engage`, `andon.release` | both are effect write, scope andon:write, tenancy tenant; the tenant-wide events `andon.engaged` and `andon.released` exist (`crates/actions/src/control/andon.rs:24-26`); the client subscription is P7 B3 |
| Roles and hiring | catalog reads, role definition, seat creation and hire | PARTIAL | `departments.list`, `job_catalogue.list`, `job_catalogue.create`, `positions.list`, `positions.create`, `positions.chart`, `roles.policy_get`, `members.set_role` | T20 U1–U2 (`crates/actions/src/positions.rs`); a job's draft anatomy and departments are set by `job_catalogue.create`; a seat's holder and executor binding are set only at `positions.create`, and `positions.update` has no binding field, so a post-create re-binding has no action |
| Presence | a stream plus a read | ABSENT | — | a match for presence over the 658 names returns 0 of 658; no presence read or topic in `crates/api` or `crates/store` |
| Building graph | none — derived from the frozen census | NO NEW SURFACE | — | a match for floor, building, room, world over the 658 names returns 0; the client's source is the 56-route census the mock already embeds, and SPEC §4.1 fixes one home room per route |
| Agent figures and inspection | the position graph and the record sheets | PRESENT | `positions.chart`, `positions.list`, `agent.run` | `positions.chart` returns the command graph and each seat's scope and holder, so the figures derive from it; inspection is the record sheets, and chat is out of scope (SPEC §14) |
| Application intelligence (B-1) | runtime and tenant-state reads | PARTIAL | `runs.list`, `runs.get`, `metrics.flow`, `metrics.usage`, `ops.pods`, `ops.logs` | the run and metric families plus the ops reads observe the app; no per-tenant worker, queue-depth or lease read exists, and the /platform and /settings reads are HTTP routes, not actions |

## 3. The plan's §9 reconciliation

The plan's building matrix (2026-12-01) marked both basement-intelligence rows absent. The registry
contradicts that for the cluster and qualifies it for hardware:

- **Cluster intelligence is present.** The T7 family serves pods, deployments, events, logs, Flux
  status and CI status, and the four gated writes act on the same objects. The game's Basement −2
  can be built on it without a new surface.
- **Hardware and OS intelligence is partial.** Host status, host logs and the destructive
  host-restart action exist through the fixed-verb agent; what is missing is a metric read (CPU,
  memory, disk, OS), so the floor can show state but not load.
- The other rows stand: strategy is absent (0 of 658), the andon actions are present, the role
  reads are present with define/hire partial, and presence is absent.

The plan's matrix is updated to point at this inventory.

## 4. The proposed units

| Unit | Surface | Owner | Order |
|---|---|---|---|
| U1 | Strategy artefacts and actions — the BMC, OM and GTM documents with their reads and writes | solution-architect and programme-architect, as a Strategy slice | 1 |
| U2 | Presence — a tenant/building presence stream and a who-is-here read | the walk P7 B5, with the API's stream surface | 2 |
| U3 | Host metrics — a CPU, memory, disk and OS read on the existing host agent | operations, extending T7's host family | 3 |
| U4 | Seat re-binding and the hire flow — a binding change on a seat, or a composed hire action | T20 (org charts), after its U1–U2 | 4 |
| U5 | Application runtime — a per-tenant worker, queue and lease read | operations, over the run and metric families | 5 |
| U6 | The client's building and figure derivation — no new backend; the census and `positions.chart` | the walk P7 B1–B2 | 6 |
| U7 | The andon subscription — no new backend; the events exist and the client subscribes | the walk P7 B3 | 7 |

## 5. What needs no new backend

- **The andon** — the two writes and the two events exist; the game renders the mirrored state and
  never fabricates it (SPEC §5). The work is the client subscription.
- **Role assumption** — view-only by design (SPEC §3); the HUD composes `departments.list`,
  `job_catalogue.list`, `positions.list` and `roles.policy_get`, and assumption emits no call.
- **The building graph** — the frozen census is the client's source; no floor, room or link read is
  needed, and the mock already embeds the census.
- **Agent figures and inspection** — `positions.chart` gives every seat's scope and holder; the
  record sheets are the existing destination reads; `agent.run` is the one direct interaction.
- **The record sheets** — the game's work surface is the existing read contract; no second backend,
  decision store or read model is proposed anywhere in this inventory.

## 6. Open questions

| # | Question | Owner | Default |
|---|---|---|---|
| 1 | The order in which the owner wants the proposed units | owner | the order in §4 |

## 7. Links

- Vision and rationale: `docs/plans/inception/GEMBA-WALK/10-change-request-002-nine-floor-building.md`
- Experience model and building map: `docs/design/GEMBA-WALK-SPEC.md` §2–§4.1
- World model: `docs/design/GEMBA-WALK-ECS.md` §3–§7
- Plan and stages: `docs/plans/GEMBA-WALK.md` §7 (P7), §9 (the building matrix)
- Registry and action contract: `docs/design/data/actions.json`, `docs/SPEC_V2.md` §10.4
- The ops family: `crates/actions/src/ops/mod.rs`
- The andon: `crates/actions/src/control/andon.rs`
- The position family: `crates/actions/src/positions.rs`, `docs/plans/T20-org-charts-and-chain-of-command.md`
