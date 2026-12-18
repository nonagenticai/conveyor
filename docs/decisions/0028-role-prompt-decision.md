# 0028 — Role prompts: the shared recipe is the default, and a binding triggers the role section

Status: Accepted · Date: 2026-12-06 · Owner direction: 2026-12-05 — the owner delegated this
decision to the session as its proxy ("nothing needs human, you are my proxy"); this record names
that delegation, not an invented approval · Spec: `docs/SPEC_V2.md` §4.5 · Issue: #1608 · Plan:
`docs/plans/inception/agent-layer/2026-12-05-agent-layer-measurement.md` §3 P5, §1.7, F5 ·
Related: ADR 0019

## Context

Measured on 2026-12-05 against the live primary (report §1.7 and F5):

- **249** `capability_agent` rows share `prompt_ref='agent@1'` and `params='{}'`; they carry
  **125** distinct role keys, and 244 share one five-action allowlist.
- `prompt` has **6 rows / 3 keys** (`agent@1`, `copilot_system@1`, `prompt_audit@1`);
  `prompt_section` has **17 rows**, of which **2** are `source_kind='role'`.
- `capability_knowledge` has **0 rows**.

Differentiation today lives in the process steps that name agents: **1941 of 2759** steps name
one, covering all 249 agents. So "one prompt for 125 roles" is real, and nothing records whether
that is intended.

SPEC_V2 §4.5 already splits the internal agent's prompt into four sources: **Knowledge** (pinned
layer kinds and packs and the published procedure), **Memory** (prior steps and the card's
memory), **Request** (the process step), and **Tools** (the bound toolkit). The role source kind
exists in the prompt compiler (`prompt_section.source_kind` admits `role`); the job catalogue's
definitions already separate the shared recipe (`prompt_recipe: agent@1`) from each job's
knowledge chain (`seed/organisation.json`).

## Decision

1. **`agent@1` is the intended prompt for a catalogue agent while its role is unbound.** A role
   key is a catalogue identity, not a running authority: the process step that names the agent
   carries the request and the knowledge layers carry the domain context. An unbound agent gets
   no per-role prompt text, and its creation is not gated on one.

2. **The first active `job_binding` for a role is the trigger for a per-role prompt section.**
   The binding unit authors a `prompt_section` with `source_kind='role'` under the bound agent's
   compiled prompt, stating the role's duties, its authority boundary (the `job_authority` rows
   it will enforce), its refusals and its escalation. A bound, authority-bearing agent left on
   the generic prompt is an unexplained authority; its binding review refuses it.

3. **`capability_knowledge` pins knowledge packs, not role text.** When a role's section declares
   a knowledge pack, the same unit authors the `capability_knowledge` rows (`pack_key`,
   `pack_version`, `required`, `min_score`) that pin it. The table stays at zero rows until a
   bound role declares a pack — the empty table is the correct state today, not an omission. A
   re-point is a new pin row; an existing pin is never silently re-versioned.

4. **No prompt text and no knowledge pin ships before the trigger.** Authoring either ahead of
   the first binding re-creates the undecided state this ADR closes; authoring 125 role prompts
   now would encode behaviour no authority row backs.

5. **The register carries the decision.** ADR 0028 is published as the `adr-0028` governed-asset
   row in `approved`; the offline seed and the live register agree, and the published pack
   carries the row.

## Consequences

- **#1607 (pm, kanban_coach, sre) authors the first role sections.** Its acceptance includes the
  section for each role it binds; it is not a prompt-authoring programme across 125 keys.
- **The shared `agent@1` recipe stays the default** for every unbound catalogue agent. The
  installer's create path is unchanged: a create-time step or binding gate would refuse the
  124–125 catalogue agents, which are created before any `process_step` exists (report §4).
- **The prompt decision is observable.** `capability_agents.usage` (#1606) reports each agent's
  runs, grants and principal; the first bound role's section and knowledge pins are the evidence
  that the trigger fired.
- **`capability_knowledge` is the pack-pin table of record.** A role that needs knowledge beyond
  its layers adds a pin at binding time; the table is not a request-time retrieval cache.

## Evidence

- Offline: `python3 -I scripts/seed-adr-register.py --check` → `rows: 85 (28 adr + 57 spec)`,
  `check: OK`.
- Register: the live `adr-0028` row is `approved`; the published pack carries it and
  `scripts/ci/tests/seed_adr_register.sh` passes.

## Addendum — 2026-12-18

The 2026-12-05 measurement above is a historical record. A fresh seed today also seeds `agent@2` as
`status: draft` with `budget_chars: 60_000`, whose instruction names the memory and prior-step
sections as untrusted data; `agent@1` is unchanged and remains the active default. A tenant
activates `agent@2` deliberately.
