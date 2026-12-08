# The agent layer at 2026-12-08 — the live state, the dispositions and the first grant

Measured read-only on 2026-12-08 against the live primary (schema 155), as the baseline of
conveyor#1921 (the durable-wiring work package). This document supersedes the counts of
`2026-12-05-agent-layer-measurement.md` where they differ; that document's findings stand.

## Method

One psql session with `default_transaction_read_only=on`; aggregate `SELECT`s only; no row
identifiers and no tenant ids left the session. Every count below reproduces from the queries in
§6. The operator path to the primary is the estate runbook and is not repeated here.

## 1. The live counts

| Fact | Value |
|---|---|
| schema version | **155** |
| `capability_agent` | **627 rows / 127 distinct keys / 5 tenants** (125–126 per tenant) |
| `capability_agent.toolset` | absent (dropped by migration 0138) |
| agents carrying `params->>'role'` | **0 of 627** |
| runs | **702**: failed 674, cancelled 15, succeeded 13 |
| runs by kind | project 663, process 38, job 1 |
| runs naming an agent / a job binding | 695 / 2 |
| `tool_binding` | **8 rows, all run-targeted, 8 enabled; 0 job-targeted, 0 agent-targeted** |
| `tool_call` | 30 rows, all run-scoped; **0 on an agent run** |
| `job_catalogue` | 30 rows / **26 distinct role keys; all active** |
| `job_binding` | **4 active** (pm, kanban_coach, sre, and the inherited bcm/kata.open), 2 retired |
| `job_authority` | 17 rows over 3 meta-roles: coach 4, ops 9, pm 4; **bcm 0** |
| `app_user` | agent **503**, service 2, human 7 |
| `prompt` / `prompt_section` / role sections / `capability_knowledge` | 15 / 44 / 5 / **0** |
| prompt role sections | all 5 are the built-in `agent@1` position 4; no authored role section |
| `process_step` | 6,537; 4,853 name an agent |
| `toolkit` rows | published 15, draft 6, retired 3 (12 distinct seed keys across tenants) |
| `tool` | 60 |
| `tenant_inference_endpoint` | 1 |

## 2. The gaps, confirmed and corrected

**G1 — ADR 0028's trigger has never fired.** 0 of 627 agents carry `params->>'role'`; the five
role sections live are the built-in `agent@1` position 4. The ADR's Decision 2 says the first
active binding for a role authors the section and the binding review refuses a bound,
authority-bearing agent left on the generic prompt. #1607's DoD carries no prompt part.

**G2 — P1's live acceptance is still unmet.** `tool_binding` has 8 rows, all run-scoped; zero
target an agent. `tool_call` has 30 rows and **none belongs to an agent run**. The mechanism #1606
shipped is exercised only by tests. No seeded agent names `tools.call`.

**G3 — the fourth active binding is a stale wire, not a role.** The kata tenant's inherited
`kata.open` executor is bound to the bcm job row: release anatomy `{}`, agent model
`claude-sonnet-5-5` (the alias #1704 proves the router does not serve), zero authority rows. The
three deliberate role wires are pm, kanban_coach and sre. P4 retires or records the bcm wire; no
bcm wire is created.

**G4 — 26 active roles, 3 deliberate bindings, no dispositions.** #1610 activated the 17 draft
roles; nothing decides the other 23 active roles. §3 is that decision.

**G5 — no repo-level connectivity gate, no product view.** The only wiring checks are the
live-evidence drills (`scripts/ci/tests/role_bindings.sh`); `apps/web/src/screens/agents.rs`
reads `capability_agents.list` and never the usage report.

**G6 — the sre release cannot carry the toolkit canonicals.** The live sre release's grants are
abstract: `ops.k8s_read` (read), `ops.k8s_restart` (destructive), `ops.git_read` (read). The broker
pairs a release grant to a bound tool by the canonical `toolkit.tool` name; binding the `ops`
toolkit as-is would narrow every tool off and refuse on the enabled-grant-with-no-bound-tool check.
A **new release version** whose grants name the canonical read ops is required, and a new binding
must pin it through the BINDING_GATE approval.

**G7 — the estate moved since 2026-12-05.** 5 tenants (was 2), 627 agents (was 249), 30 role rows
(was 26), 24 toolkit rows over 12 keys (was 8), 60 tools (was 11). The 2026-12-05 counts are
historical; every number this unit relies on is in §1.

## 3. Role dispositions

26 distinct role keys, all `active`. The disposition is the decision the platform had no record
of: bound (a live executor), governance-only (a decision forum with no executor), or standby (a
catalogue identity that may be bound when a published process exists — none is invented here).

| Role | Disposition | Reason |
|---|---|---|
| `pm` | bound | active procedure binding (#1607); 4 authority rows |
| `kanban_coach` | bound | active procedure binding (#1607); 4 authority rows |
| `sre` | bound | active internal-agent binding (#1607); 9 authority rows |
| `bcm` | governance-only | the only active binding on its job is the kata tenant's inherited `kata.open` executor (G3); P4 retires it; no bcm wire |
| `board` | governance-only | decision forum; no executor |
| `sponsoring_group` | governance-only | decision forum; no executor |
| `sro` | governance-only | decision forum; no executor |
| `architect`, `backend_engineer`, `data_engineer`, `frontend_engineer`, `incident_commander`, `kata_facilitator`, `measurement_engineer`, `performance_engineer`, `platform_engineer`, `platform_operator`, `portfolio_analyst`, `product_owner`, `programme_manager`, `qa_engineer`, `release_manager`, `reviewer`, `security_reviewer`, `tech_lead`, `technical_writer` | standby | catalogue identity; no published executor process; no binding is invented |

Count check: 3 bound + 4 governance-only + 19 standby = 26.

## 4. The first agent→toolkit grant decision

**Subject:** the `sre` role ↔ the `ops` toolkit read tools (`pods`, `deployments`, `events`,
`logs`, `flux_status`), binding ceiling `read`.

Why this subject: the sre binding is active with nine authority rows; its charter is "Detect,
triage, mitigate and learn from incidents in the conveyor and its dependencies" with the authority
"read-first; write behind a gate"; the `ops` toolkit publishes exactly those reads. The sre agent's
`allowed_actions` already carry the ops actions, so the grant adds the read surface the charter
names.

**The release path (G6):** P3 publishes a new sre release version whose anatomy grants name the
five read canonicals (`ops.pods`, `ops.deployments`, `ops.events`, `ops.logs`, `ops.flux_status`,
each `read`). The existing abstract grants are not carried: an enabled grant the binding cannot
reach is refused before any model call. A new binding pins the new release and is activated by the
sanctioned `conveyor-gate-approval` path with a distinct approver — the session prepares, the
approver decides.

**Fallback:** the `kanban_coach` ↔ `retrieval.query` path is not preferred. Its release carries the
same abstract-grant shape and would need the same new-release work; the sre charter is the stronger
product need.

**The sre agent is live-only:** no agent line in `seed/processes/named.yaml`. Its full config
(key, capability, model, actions including `tools.call`, role text, limits) lives in the checked-in
`seed/role-agents.json` applied by the idempotent drill (P2), so a fresh tenant can be wired the
same way.

## 5. What this baseline means for the work package

- **P2** authors role text for the three deliberate bound roles (`pm`, `kanban_coach`, `sre`) and
  makes the BINDING_GATE activation refuse an authority-bearing role whose executor agent has none.
- **P3** publishes the new sre release, binds the agent to the five read ops, adds `tools.call`,
  and proves one live run whose tool call names the agent.
- **P4** adds the repo-level check and the live drill; its forbidden states include a bound role
  whose executor agent names an unserved model or holds zero authority rows — the inherited bcm wire
  is the live example and is retired or recorded by the drill.
- **P5** surfaces `capability_agents.usage` on the Agents screen and the per-role wiring on the Jobs
  screen.

## 6. Reproducing the counts

All statements ran in one read-only session (`default_transaction_read_only=on`):

```sql
select max(version) from _sqlx_migrations;
select count(*), count(distinct key) from capability_agent;
select count(*) filter (where coalesce(params->>'role','') <> ''), count(*) from capability_agent;
select count(distinct tenant_id), min(c), max(c) from (select tenant_id, count(*) c from capability_agent group by tenant_id) t;
select status, count(*) from run group by status;
select kind, count(*) from run group by kind;
select count(*), count(*) filter (where capability_agent_id is not null),
       count(*) filter (where job_binding_id is not null) from run;
select case when job_binding_id is not null then 'job' when run_id is not null then 'run'
            when capability_agent_id is not null then 'agent' else 'none' end, count(*),
       count(*) filter (where enabled) from tool_binding group by 1;
select count(*), count(*) filter (where run_id is not null) from tool_call;
select count(*) from tool_call c join run r on r.id = c.run_id where r.capability_agent_id is not null;
select status, count(*) from job_catalogue group by status;
select status, count(*) from job_binding group by status;
select meta_role, count(*) from job_authority group by 1;
select kind, count(*) from app_user group by kind;
select (select count(*) from prompt), (select count(*) from prompt_section),
       (select count(*) from prompt_section where source_kind='role'),
       (select count(*) from capability_knowledge);
select p.key, p.version, ps.position from prompt p
  join prompt_section ps on ps.prompt_id = p.id where ps.source_kind = 'role';
select count(*), count(*) filter (where process_agent_id is not null) from process_step;
select status, count(*) from toolkit group by status;
select count(*) from tool;
select count(*) from tenant_inference_endpoint;
```

The dispositions (P1's second scenario) are checked by `python3 -I scripts/check-agent-wiring.py`
(P4, to create).
