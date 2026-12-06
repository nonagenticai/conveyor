# conveyor — agents, their roles and their toolkits: measured state and improvement plan

## Context

This is the measurement of conveyor's **agent layer** — its roles, its executors and its
toolkits — taken on **2026-12-05 against `origin/main` (schema 133) and the live production
primary**, then attacked by three fresh validation agents. Two premises were overturned and one
improvement plan was rejected outright; §6 records what survived.

**The finding, in one paragraph.** conveyor's agent layer is not under-built — it is built,
specified and defended, and **never switched on**. 249 agents are installed and 1941 published
process steps name them, so they are reachable in schema. But only **4 have ever run**, those 661
runs are **96% failed**, the dominant failure is the inference endpoint refusing the call, the
per-agent tool grant column is **write-only and read by nothing**, no agent carries the broker's
dispatch action, and 24 of the 26 defined roles have no binding. The improvement work is
therefore not "build the agent platform" — it is **make one agent run succeed, then fill the two
empty grant slots**, in that order.

### Method

| Step | What | Result |
|---|---|---|
| Discovery | 5 parallel read-only agents (agent runtime, toolkit subsystem, roles/surfaces, live agent configs, live toolkit estate) | code + schema + production facts, each `file:line`-cited |
| Parent verification | re-ran every load-bearing claim as `SELECT`; diffed `main` vs `origin/main` | one premise **overturned**, one correction accepted |
| Analysis | 1 fresh agent given the evidence, asked for the design | overturned the "orphan" premise; found the real reachability path |
| Validation | 3 fresh adversarial agents — production numbers, code citations, plan feasibility | **22/24 counts reproduce; the plan and the citations both returned NO.** See §6 |

**Three claims this report does not make**, because measurement killed them:

1. ~~"248 of 249 agents are orphaned."~~ **False.** Reachability is not `job_binding`; it is
   `process_step.process_agent_id` (FK, `migrations/0035_process_tree.sql:150,155`). Live: **1941
   of 2759 steps name an agent, covering all 249, 1929 inside `published` processes**.
   `job_binding` is a second, organisational layer.
2. ~~"The retired procedure binding violates SPEC_V2 §4.4."~~ **False.** `SPEC_V2.md:266-268`
   permits *either*, enforced by the CHECK `job_binding_has_executor (process_id IS NOT NULL OR
   capability_agent_id IS NOT NULL)` at `migrations/0040_organisation.sql:188`.
3. ~~"Grant `tools.call` and bind on the `job_binding`."~~ **Unreachable as scoped.** See §3 P1.

Anyone re-deriving this state from `job_binding` alone reaches conclusion 1. That is itself
finding F7.

---

## 1. What is actually deployed (live primary, schema 133, 2026-12-05)

> Every table is `FORCE RLS` + `tenant_isolation`. All counts here are **superuser, cross-tenant**.
> No single tenant holds 249 agents: `kata` holds 125, `nonagentic` 124.

### 1.1 The four surfaces an agent meets, and three disjoint permission mechanisms

| # | Surface | What it is | Gate | Live |
|---|---|---|---|---|
| 1 | **`/mcp`** (`crates/actions/src/mcp.rs`, SPEC.md §4.5 D19) | `tools/list` + `tools/call` read the **same** registry as HTTP and run the **same** `invoke`; a tool a role cannot call is **absent** from `tools/list`, not listed-then-refused. Credentials fail closed at the transport (401). Plus the **tasks extension** (S06c): `tasks/get\|update\|cancel` backed by the run | `channel_action_grant` per channel kind | **116** (mcp 115, telegram 1) |
| 2 | **`tools.call`** (`crates/actions/src/tools.rs:29`, SPEC_V2 §11.3) | "the one action a job uses to reach a tool". Closed input: `run_id`, `tool` (`<toolkit>.<operation>`), `input`, optional `step_id`. A caller **never** names a destination, URL or credential — the binding resolves all three. Spec effect deliberately `read`; the broker reads the real effect from rows, compares to the ceiling (`403 tool_effect_forbidden`), applies the destructive gate | `tool_binding` + effect ceiling + release grant | **0 of 249 agents** |
| 3 | **`capability_agent.allowed_actions`** | the agent's direct conveyor-action surface; an unregistered name is refused `capability_not_ready/unknown_action` **before any model call** | the agent row | **244 of 249** share one 5-action list |
| 4 | **`tools.resume`** (`crates/actions/src/tools.rs:101`) | continues an operation that exceeded the tool's timeout, via a broker-minted `resume_token` whose input hash must match the pending row | the pending call | never exercised |

**Three permission mechanisms, none subsuming another:** `channel_action_grant` (machine sessions
over `/mcp` and Telegram), `tool_binding` + `tools.call` (estate tools, per `job_binding` or run),
and `allowed_actions` (direct actions, per agent row). Surface 1 is what an **external** agent —
including a Claude Code session — actually uses; surfaces 2–4 are the **internal** executor's. The
registry holds ~656 action declarations; the served OpenAPI projection 709 operations.

### 1.2 The executor layer — full, and reachable in schema

| Fact | Value |
|---|---|
| `capability_agent` | **249**, all `status='active'`, **125 distinct keys** (`UNIQUE (tenant_id, key)`, so the catalogue is re-created per tenant) |
| Provenance | `conveyor migrate --process-catalogue --tenant <slug>` (`seed/processes/README.md`): **124 rows in `nonagentic` spanning 2026-11-13→11-19** (123 on 11-13 alone), all `local-llm`; **125 rows in `kata` on 2026-12-01**, all `claude-sonnet-5-5` |
| Process steps naming an agent | **1941 / 2759**, all 249 distinct agents; 1929 `published`, 12 `retired`; **0 unreferenced agents** |
| `process` / `procedure` | 697 / 858 |
| Runs | **665 total, 661 agent runs** — and **663 are `RunKind::project`, 0 of which carry a `job_binding_id`** |

### 1.3 Agent configuration — structurally rich, semantically flat, and partly dead

All 249 share `prompt_ref='agent@1'`, `params='{}'`. **248 of 249** also share
`max_iterations=12`, `timeout_secs=300` — the outlier is `development_source_security_patch`
(`nonagentic`) at `max_iterations=11`, `timeout_secs=1200`. Their `allowed_actions` take exactly
**three** values across 125 role keys:

| `allowed_actions` | agents |
|---|---|
| `documents.compose, documents.get, documents.list, cards.get, cards.comment` | **244** |
| that + `coach.triage` | 2 |
| *(empty)* | 3 |

Three columns added by `migrations/0035_process_tree.sql` are **populated with nothing**:

| Column | Live value | Read by |
|---|---|---|
| `role` | **`process_agent` on all 249** — a constant discriminator, not a role | discriminator only |
| **`toolset text[]`** (`0035:202`) | **`'{}'` on all 249** | **nothing.** The seeder writes it (`crates/store/src/process_seed.rs`), whose own comment says *"empty today"*; no executor code reads it |
| `process_key` | **null on all 249** | — |

`seed/processes/*.yaml` contains **zero** `toolset` declarations, while `seed/processes/named.yaml`
does declare agents. A store test asserted the slot worked — *"a tool agent is identified by its
toolset"* (`crates/store/tests/process_tree.rs`).

### 1.4 Run outcomes — the measurement nobody has done

| Fact | Value |
|---|---|
| Run status | **641 failed, 12 cancelled, 9 succeeded, 3 running** — a **96.4% failure rate** |
| Dominant error class | `process_step_failed` **636**, message `step 1 (agent) failed: action-external-refused: inference refused the call with 400` (24 of them **401**) |
| Agents that have **ever** run | **4 of 249** — `cap.kanban_coach.handle_error` **598 runs / 594 failed / 0 succeeded**; `project_start_request_analysis` 31/26/4; `architecture_task` 22/13/5; `cap.kanban_coach.handle_error.v2` 10/8/0 |
| Model used | **`local-llm` on all 661.** The 125-agent `claude-sonnet-5-5` fleet installed into `kata` on 2026-12-01 has **zero runs** |
| Last success | **2026-11-29**. Activity was a burst: 494 runs on 2026-11-15 (493 failed), 97 on 11-16, then ~nothing |
| One timeout signature | `agent.timeout: the agent ran 300001 ms; its cap is 300000 ms` (8 runs) — the 300 s ceiling biting exactly |

### 1.5 The role layer — seeded, almost entirely unbound

| Fact | Value |
|---|---|
| `job_catalogue` (SPEC_V2 §6 roles) | **26** — 22 seeded (`seed/organisation.json`) + 4 governance (`board`, `bcm`, `sponsoring_group`, `sro`); **9 `active`, 17 `draft`** |
| `job_release` / `job_binding` | 6 / **2** — one `internal_agent`/`active` on agent `kata.open` in tenant `kata`; one `procedure`/`retired` in `nonagentic`. **`nonagentic` has zero active bindings** |
| `job_authority` | **0** — the §6 "authority matrix" has no rows |
| `position` / `position_authority` / `position_delegation` | 1 / 1 / **0** |
| `job_department` | 22 |

### 1.6 The tool layer — built, governed, and never served to an agent

| Fact | Value |
|---|---|
| `toolkit` | **8**, all version 1 — 4 `published` (coding, image_gen, speech, transcription), 4 `draft` (artifacts, billing, retrieval, worker_management) |
| `tool` | **11** — read 7, spend 3, write 1; `handler_action` null on none; **6 of 8 toolkits have exactly one tool** |
| `tool_binding` | **7 — all `on_run`, zero `on_job`** |
| `tool_call` | **30 rows, 5 tools, 3 runs, 2026-11-19→11-27.** FK `tool_call.run_id → run(id)` verified (`0055:168`); all 3 runs have `capability_agent_id` NULL and are **still `status='running'` 8+ days later** |
| **The decisive number** | Those 3 runs are not agent runs. **661 agent runs have produced zero tool calls** |
| `tool_promotion` / `tool_source` | **0 / 0** |
| Seed drift | 9 seed files vs 8 live: **absent live** `lean4`, `ops`, `scientific`, `webscraper`; **unseeded live** `artifacts`, `billing`, `worker_management` |

### 1.7 Prompt, knowledge and principals

`prompt` **6 rows / 3 keys** (`agent@1`, `copilot_system@1`, `prompt_audit@1`, each ×2 tenants,
all `active`); `prompt_section` **17** (`system` 6, `knowledge` 2, `process` 2, `project_card` 2,
`capability` 2, `role` **2**, `memory` 1); `capability_knowledge` **0**; `capability_relation` **0**.
So 125 distinct role keys resolve to **one generic prompt**, and two of SPEC_V2 §4.5's four prompt
sources contribute nothing.

`app_user`: **human 4, service 2, agent 0** — against `docs/SPEC.md:141`, "the agent is a
first-class principal, not a borrowed human".

---

## 2. Findings

**F1 — The layers are each correct and mutually unreachable.** Agents run. Roles exist (26) but
are unbound (2). Toolkits are published (4) but no agent carries `tools.call` (0/249) and no
binding is job-scoped (0/7). The seams are finished and well defended —
`crates/actions/src/workflow/agent.rs:486-617` projects bound tools with effect-ceiling *and*
release-grant narrowing, refuses a granted op the binding cannot reach **before any model call**
(`:599-616`), and defaults to "an empty allowlist, never allow all" (`:570`). **The mechanism is
complete. The grants were never made.** Because the four surfaces are gated by three disjoint
mechanisms, "what may this agent do" has three different correct answers depending on which
surface you ask.

**F2 — There is a per-agent tool grant slot, and it is dead.** `capability_agent.toolset`
(`0035:202`) is written by the seeder, exercised by a store test, and **read by no executor code**.
Its own source comment says *"empty today"* and it is empty on all 249 rows. Meanwhile the live
mechanism (`tool_binding`) can only target a `job_binding` or a run — and **663 of 665 runs are
`project`-kind with no `job_binding_id`**, so even a granted `tools.call` projects nothing into
them. **This is the precise answer to "how does an agent get a toolkit": there are two designed
slots, both empty, and neither can reach the runs that exist.**

**F3 — The tool estate has never served an agent.** 30 `tool_call` rows, 5 tools, 3 runs, none an
agent run, all three still `running` 8+ days later, nothing since 2026-11-27. SPEC_V2 §11 claims
"a job's access is a binding with an effect ceiling"; in production every binding is per-run and
ad hoc, so no reviewable durable grant exists anywhere.

**F4 — The agent layer does not work, and nothing has measured it.** 636 of 665 runs failed on
`action-external-refused: inference refused the call with 400/401`. Only 4 of 249 agents have ever
run. The most-used agent is `cap.kanban_coach.handle_error` — **598 runs, 594 failed, 0
succeeded** — so the kanban coach is an error handler failing on 99.3% of its inputs, while
§6.2's recursion guard ("one card per `(card_id, signature)` while open") is exactly the mechanism
meant to stop that. The newest 125-agent fleet has never run at all.

**F5 — 125 role keys collapse to one capability profile.** 244 of 249 share one 5-action
allowlist, all share `agent@1`, and `toolset`/`process_key` are empty/null on every row.
Differentiation lives in the *process steps* that name agents, not in the agents. "An agent's
role" is a naming convention, not a configuration.

**F6 — "Role" means five different things.** (i) permission — `tenant_role_scope`, CHECK
`admin|member|viewer|kata_executor` (`0028:31-38`), rendered by `apps/web/src/screens/roles.rs`;
(ii) organisational — `position` / `raci_assignment` (`0119:35-55`, `0121:24`); (iii) meta-job —
`job_catalogue.job_key`, SPEC_V2 §6:735-833; (iv) runtime — `prompt_section.source_kind='role'`
(2 rows) and `capability_agent.params->>'role'` (0 rows, `0031:15,34`); (v) **`capability_agent.role`**
— a first-class column, constant `process_agent` on all 249. Plus (vi) the ~20 Claude-Code role
skills in `CLAUDE.md`, with **zero** representation in `seed/` or `governance/`. The two web
screens share no vocabulary with each other.

**F7 — Nothing in the product can see any of this.** `capability_agents` exposed only
`create|update|list|get` — **no retire, no usage report**. The toolkit subsystem *does* have one
(`tools.usage`, `zero_use` at `crates/actions/src/toolkits/usage.rs:54,67,71,110-118`). So the
platform could report a dead tool but not an unwired agent, an unbound role, an unreachable
toolkit, or a 96% run failure rate. Every number in this report came from hand-written SQL.
**This is the root cause of F1–F6 surviving unnoticed.**

**F8 — The authority gate exists, runs on every invocation, and is open by absence.** The
mechanism is real: `store::job_authority::enforce_run_tx` (`crates/store/src/job_authority.rs:290`)
is called on **every** invocation (`crates/actions/src/invoke.rs:1205`) and maps `Forbidden` to
`403 job_authority_forbidden` citing SPEC_V2 §6.7; `architecture.rs:1481,1785,2029` refuse
`requester_is_approver/reviewer/waiver_owner`; `scripts/check-t4-coach-gate.py` is an executable
gate for the §6.2 coach clauses. **But the match arm is `Ok(()) | Err(RunNotFound) => {}`** — a run
with no job binding, or with no authority rows, passes silently. With `job_authority` at **0
rows** and **663 of 665 runs carrying no `job_binding_id`**, the gate enforces nothing. What is
missing is rows, not mechanism.

**F9 — The agent has no principal, and minting one is not as simple as it looks.** `app_user` has
**no `tenant_id`** (`0001_platform.sql:43-54`) while agent keys are `UNIQUE(tenant_id,key)` — so
per-key minting yields **249** rows across two tenants, not 125. `oidc_subject` is `UNIQUE`
(`:55`) and no subject format is specified, so a key-only subject **collides on the second
install**. No collision with the existing `licence:<subject>` service principals
(`crates/auth/src/machine.rs:258`) — different prefix.

**F10 — Limits are duplicated but currently agree.** `MAX_ITERATIONS=20` / `MAX_TIMEOUT_SECS=1200`
(`crates/domain/src/capability.rs:17,20`, validated `:211-235`), SQL CHECKs (`0020:48-51`, widened
to 1200 by `0114:11`), and `DEFAULT_TIMEOUT_MS=300_000` / `MAX_TIMEOUT_MS=1_200_000`
(`crates/workflow/src/agent.rs:30,33`, checked in `caps()` `:183-190`). A 1201 s row is **already
refused today**. The only real defects are the stale comment at `0020:45-46`, the stale records
in the store/action doc comments and the data-architecture plan, and the duplicate workflow
constants — and §1.4 shows the 300 s ceiling *does* bite (8 runs died at 300001 ms).

---

## 3. Improvement plan

The plan below is the **revised** one. The first draft proposed seven steps; **two of the three
fresh validators returned NO.** The plan validator proved P1 unreachable, P6's acceptance already
green and §4's create-gate broken; the citations validator proved F8 overstated and three
citations shifted. Every correction is folded in, and §6 records what each validator found.

### P0 — Make one agent run succeed. *Everything else is unmeasurable without this.*

636 of 665 runs failed on `action-external-refused: inference refused the call with 400/401`, all
on `local-llm`, last success 2026-11-29. `tenant_inference_endpoint` holds **1 row** (tenant
`nonagentic`); the estate has a known endpoint-drift trap where the tenant inference endpoint
reverts to the public URL. **This report does not diagnose it** — that is an operations question
about a live entitlement, and guessing here would be worse than saying so.

*Acceptance:* one `cap.kanban_coach.handle_error` run reaches `succeeded`, and the
`inference_call` ledger (799 rows) shows a 2xx for it.

### P1 — Fill the agent→tool grant, and delete the slot that cannot work

F2 is the architectural core. Two designed slots, both empty:

- **`capability_agent.toolset`** — written by the seeder, read by nothing. **Delete it** in the
  same migration. A second grant mechanism that no code reads is debt.
- **`tool_binding`** — the live mechanism, but it targets only `job_binding_id | run_id`
  (`0055:102-125`), and **663 of 665 runs are `project`-kind with no `job_binding_id`**
  (`crates/store/src/run.rs` requires it only for `RunKind::Job`).

Smallest coherent change: add **`tool_binding.capability_agent_id`** as a third target, relax the
XOR to exactly-one-of-three, and let the executor resolve it for **any** run kind — reusing the
existing ceiling and release-grant narrowing at `workflow/agent.rs:486-617` untouched.

*Acceptance:* an agent run projects ≥1 brokered tool, and `tool_call` gains a row whose
`run.capability_agent_id` is non-null — today that count is **0**.

### P2 — Stop the coach error loop

`cap.kanban_coach.handle_error`: 598 runs, 594 failed, 0 succeeded; 573 on one card in 27 minutes,
`run.attempt` walking 1…573, and **zero `coach_interruption` rows for those cards** — so §6.2's
guard on `(card, signature)` interruptions would not have fired. The acceptance therefore bounds
repeated **runs** per `(card, process)` per window.

*Acceptance:* the same signature does not produce a second run while the first is open, and a
sixth root run for a card holding five terminal failed runs of one process inside an hour is
refused `409 run_repeat_exhausted`.

### P3 — Wire the active roles through `job_binding` (needs a human)

9 active roles, 0 bindings. **Not as simple as it looks:** `job_bindings.create` demands a
*published* process whose `source_asset_id` is `Approved`, and a binding is **never born live** —
an approved `BINDING_GATE` decision flips it. Under separation of duties no session may write that
approval. Start with `pm`, `kanban_coach`, `sre`; wire no `draft` role.

### P4 — Give the wired roles authority rows (the gate already exists)

Per F8 the enforcement mechanism is **already written and already runs on every invocation** —
`enforce_run_tx` at `invoke.rs:1205`. So P4 is **rows, not code**: `job_authorities.set`
populates `job_authority` for each wired role. It is inert until P3 gives runs a binding.

*Acceptance:* each active role has ≥1 `job_authority` row, and a run under that binding attempting
a non-granted action is refused `403 job_authority_forbidden`.

### P5 — Differentiate the prompt, or record that one prompt is intended

125 role keys on one `agent@1`, `capability_knowledge` = 0. Either author per-role prompt sections
or write the ADR that says the catalogue agents deliberately share one prompt. **Do not leave it
undefined** — that is the state that produced F5. An ADR alone satisfies this, so the ADR must be
a *decision*, not a blessing of the status quo.

### P6 — Attribution (blocked on a format decision)

Per F9, minting `app_user(kind='agent')` needs a **subject format** first, because `oidc_subject`
is `UNIQUE` and keys are per-tenant. The derivable choice is `agent:<tenant_id>:<key>` (no
collision with `licence:<subject>`), minted at `capability_agents.create` **and** the catalogue
seeder, plus a backfill.

*Acceptance:* `count(*) from app_user where kind='agent'` equals the number of distinct
`(tenant_id, key)` pairs, and every agent-run `action_invocation` carries it.

### P7 — Limits: pin the parity, correct the stale records

Per F10 the acceptance already passes, so this is not a step on its own. Add one parity test
pinning the SQL CHECK bounds to `conveyor_domain::capability::{MAX_ITERATIONS, MAX_TIMEOUT_SECS}`.
⛔ **Do not edit `migrations/0020_capability.sql`**: `sqlx::migrate!` embeds a checksum per file —
a comment-only edit changes the bytes and every existing database would refuse to start with
`VersionMismatch`, while the local ledger script (versions only) and fresh test databases stay
green. Correct the stale record in the editable places: the store/action doc comments and
`docs/plans/02-DATA-ARCHITECTURE.md`. Do not delete `DEFAULT_TIMEOUT_MS`/`MAX_TIMEOUT_MS` (a
deliberate 2026-11-29 decision), and do not change the 300 s default.

### P8 — Make the layer measurable (the instrument, F7)

New action `capability_agents.usage`: per agent and window, the runs by outcome, the last run and
its status, the bound tool count, the bound job-binding count and the principal subject, plus the
agent row itself so an agent that never ran is a row of zeros. Modelled on `tools.usage`. It is
**not** added to the MCP connector's default actions: the report is an operator surface.

*Acceptance:* every number in §1.2–§1.7 is reproducible from the action, without hand-written SQL.

### Ordering

**P0 is first and is a hard gate for the live half.** P1 is the architectural core. P2 is
independent. P3–P6 are sequential and each needs a human for its gate. P7 and P8 ride the code
unit. The earlier claim that "P0 the instrument is a prerequisite for everything" is withdrawn —
P1's own acceptance is measurable without it.

---

## 4. Delete and reconcile

- **Delete `capability_agent.toolset`** (`0035:202`) in P1's migration. Write-only, read by
  nothing, empty on all 249 rows, and its own source comment admits it.
- **Do NOT add a create-time gate requiring a step/binding reference.** It breaks the installer:
  `seed/processes/README.md:19-24` runs `seed_catalogue` first, every agent pins `prompt: agent`,
  and no `process_step` exists yet — a step-reference gate at create would refuse all 124/125
  agents.
- **Reconcile `seed/toolkits/*.json` with live** (4 absent, 3 unseeded) — extend the existing
  `scripts/ci/tests/seed_status_drift.sh` rather than adding a new check.
- **`tool_promotion` and `tool_source` are 0 rows.** Populate or drop.
- **The 17 `draft` `job_catalogue` roles.** Bind on a schedule or retire.
- **The ~20 harness role skills** (`CLAUDE.md`): represent them or document them as harness-only.
- **Do NOT prune the 249 agents.** 1941 published steps depend on them, and 0 are unreferenced.
- **The 3 zombie `running` runs** holding all 30 tool calls since 2026-11-19 — reap or cancel.

---

## 5. Verification

No claim here is accepted on a sub-agent's word. The re-verification that produced it was a set
of read-only `SELECT`s against the live primary, run through the estate's private runbook (the
access command and host are deliberately not reproduced in this public repository), plus a diff
of `main` against `origin/main` for the cited files.

That diff is why this report is written against `origin/main`: `crates/actions/src/workflow/agent.rs`
moved **+96 lines** (D78 run steering — a pause boundary, nudge injection, `run_live` 409),
shifting every citation past `:749`. It does not touch anatomy overrides, `allowed_actions`
projection or the limits, so the findings stand.

No step requires a local Rust compile — the repository's preflight is the verdict. Each P-step's
acceptance above is its gate, and per the repository's delivery contract each becomes **one
issue, one branch, one PR**.

---

## 6. Validation results

Three fresh agents attacked this report. Summary:

**Numbers agent — verdict YES with 3 corrections** (22 of 24 counts reproduced independently):
- "all 249 uniform at 12/300" → **248/249**; outlier `development_source_security_patch` at 11/1200.
- "123 rows, one bulk import" → **124 rows spanning 2026-11-13→11-19**.
- **F4(iv) was wrong**: `capability_agent` has a first-class **`role`** column, non-null on all 249
  (`process_agent`), plus unmentioned **`toolset`** (`{}` on all) and **`process_key`** (null on
  all). → folded into §1.3 and F6.
- Confirmed the decisive claim: FK `tool_call.run_id → run(id)` (`0055:168`), all 3 runs resolve,
  `capability_agent_id` NULL on all three, all `kind='project'`, still `running`.
- Confirmed `tools.call` is the real literal (`crates/actions/src/tools.rs:29`) and that **0 of
  249 contain any `%tool%` substring** — so the finding is not vacuous.
- Identified tenant `01a226dd-…` as **`kata`**, resolving an open question.

**Plan agent — verdict NO**, nine findings. All folded into §3–§4: P1 unreachable (project-kind
runs carry no `job_binding_id`); P6's acceptance already green; P5's count wrong (`app_user` has no
`tenant_id` → 249, and `oidc_subject` collides); P3 names no self-approval code; P2 needs a
human-approved gate; the instrument is not a prerequisite; P1's subject undefined; §4's create-gate
breaks the installer; a seed-drift check already exists.

**Citations agent — verdict NO** (three findings, all folded in):
- **F8 was overstated.** Self-approval prevention **is code, not prose**: `enforce_run_tx` runs on
  every invocation and refuses `403 job_authority_forbidden`; `architecture.rs` refuses
  `requester_is_approver/reviewer/waiver_owner`; `scripts/check-t4-coach-gate.py` gates the §6.2
  coach clauses. → F8 and P4 rewritten.
- **§4.4 misattribution.** `ensure_executor_refs_tx` only checks supplied ids exist; the either/or
  is the CHECK at `0040_organisation.sql:188`. → corrected.
- **Line shifts.** Broker projection is `:486-617` (the pre-model-call refusal is `:599-616`), the
  stale comment is `0020:45-46`, RLS is `0055:134-138`, and SPEC_V2 §6 runs to `:833`. → corrected.
- **F7 survives a repo-wide search**: `crates`, `scripts`, `apps`, `governance`, `docs`, `seed`
  yield only `tools.usage`; `metrics.reconcile` is billing cost, not wiring; **no script gates
  agent, role or toolkit connectivity.**

**Where the two validators contradicted each other, the parent resolved it.** The plan agent said
"there is no self-approval refusal"; the citations agent said enforcement exists. Both were right
about different crates. Verified directly: `crates/store/src/job_authority.rs:290` defines
`enforce_run_tx`, and `crates/actions/src/invoke.rs:1205` calls it on every invocation — so the
mechanism exists and the plan agent's claim was about a different module. The corrected F8 records
the nuance that makes it matter: the arm is `Ok(()) | Err(RunNotFound) => {}`, so an unbound run
passes silently.

---

## 7. Open questions

1. **Why does inference refuse the call?** 636 runs, `400` (and 24 `401`), all `local-llm`, last
   success 2026-11-29. `tenant_inference_endpoint` has 1 row. Not diagnosed here — it is a live
   entitlement/configuration question and P0 gates on it.
2. **Which agent needs which toolkit?** P1 has no subject until this is answered: the three
   shipped workflows are card-brief / card-note / document-revise, none an external service. If
   the answer is "none", P1 reduces to deleting `toolset` and recording the decision. The shipped
   change fills the *mechanism*; a durable grant is made per named need.
3. **Is per-tenant duplication of the 125-key catalogue intended?** `UNIQUE (tenant_id, key)` means
   every new tenant re-installs 124–125 agents, and `tool_promotion` (the platform-catalogue
   concept, §11.5) is empty — so there is no shared-agent mechanism today.
4. **Should the 3 zombie `running` runs be reaped, and by what?** They hold every `tool_call` row
   and have been `running` since 2026-11-19.
5. **Is a 96% run failure rate acceptable to ship against?** 641 of 665 runs failed and the
   platform's own coach agent has never succeeded. This is a question for the owner, not for this
   report.
