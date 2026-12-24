---
document: architecture/preliminary/architecture-skills-framework
version: 1
status: adopted
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: T9, P0
rationale: the Preliminary-phase Architecture Skills Framework — the seven categories, the recorded role assessment baseline, the maturity-stage mapping and the role development paths — adopted by the owner on 2026-12-19 (Table B #3) and covering both the conveyor architecture roles and the Claude Code agent/skill layer.
---

# Architecture Skills Framework — seven categories, baseline and role development paths

**Adopted under the Preliminary phase by the owner on 2026-12-19** (decision `Table B #3`,
`DECISION-REGISTER.md` §2b on the #3100 package; decision date and adoption date 2026-12-19). This
page authors the seven-category assessment, the maturity-stage mapping and the role development
paths; the `architecture_skill_assessment` rows are the dated record
(`migrations/0054_architecture.sql:338-360`). No proficiency is invented: the baseline is the
recorded receipt; the paths are authored targets to be adopted through `architecture.skills_assess`.

## 1. The seven categories

The category keys are the schema and domain vocabulary (`crates/domain/src/architecture.rs`
`SKILL_CATEGORIES`, `migrations/0054_architecture.sql:344-346`; `SPEC_V2.md` §8.1; owner deck 1
slide 25).

| key | Category (TOGAF Architecture Skills Framework) | Example skills (deck slide 25) |
|---|---|---|
| `general` | General skills | Leadership, teamwork and interpersonal skills |
| `business` | Business skills and methods | Business cases, business processes and strategic planning |
| `architecture` | Architecture skills | Modelling, building blocks, application and role design, systems integration |
| `programme_management` | Programme and project management | Business change, project methods and tools |
| `it_knowledge` | General IT knowledge | Application brokering, asset management, migration planning and service levels |
| `technical` | Technical IT skills | Software engineering, security, data exchange and data management |
| `legal` | Legal environment | Data protection, contracts, procurement and fraud |

Each role is assessed per category at proficiency **0–5** (`architecture_skill_assessment.proficiency`
CHECK `BETWEEN 0 AND 5`, `migrations/0054_architecture.sql:347`), with `role`, `job_key`,
`assessed_at` and `evidence` (table at `:338-360`).

## 2. Baseline (measured, recorded)

The recorded baseline is the skills assessment `9ce8e8d6-d665-47b6-bde7-4dcf33411686` in the live
receipt `docs/evidence/t9-live/architecture-reads-20261210T194140Z.json` (`skills_list`), 2026-12-10:

| Role (as recorded) | general | business | architecture | programme_management | it_knowledge | technical | legal |
|---|---:|---:|---:|---:|---:|---:|---:|
| programme architect (maintainer sessions under the owner's authority) | 3 | 2 | **5** | 2 | 4 | **5** | 1 |
| maintainer sessions (AI) | 3 | 1 | 3 | 1 | **5** | **5** | 0 |
| sponsor / owner | **5** | **5** | 3 | 3 | 3 | 1 | 1 |
| outside contributor | 1 | 1 | 1 | 0 | 3 | 3 | 1 |
| business change manager (position, unstaffed) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| programme manager (position, unstaffed) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

Two roles are recorded as unstaffed positions and score 0 in every category; that is the honest
baseline, not a missing data point. Total: **6 roles × 7 categories = 42 proficiency rows**.

## 3. Maturity-stage mapping

The Skills Framework is aligned to the maturity model
(`architecture-maturity-model.md`) — the skills a role needs at each development stage (deck
slide 25: "Align skills development with the maturity stages to guide training and recruitment").

| Category | Stage 1 (Defined — the team runs the process) | Stage 2 (Managed — the capability measures itself) |
|---|---|---|
| `general` | Every architecture role: leadership, teamwork, communication (≥ 2). | Every role ≥ 3; sponsorship and escalation practised. |
| `business` | Architecture roles understand the business case, process and strategy link (≥ 2). | Business linkage (dimension 3) is measured from evidence (≥ 3). |
| `architecture` | The architect role models building blocks, views and artefacts to the standard (≥ 3); modellers ≥ 3. | Architecture practice measured and improved (≥ 4). |
| `programme_management` | Architecture work planned and gated as projects/tranches (≥ 2). | Portfolio and runway planned from measured capacity (≥ 3). |
| `it_knowledge` | Application, data, technology landscape and service levels (≥ 2). | Migration planning and service levels measured (≥ 3). |
| `technical` | Technical architecture roles: software engineering, security, data management (≥ 3). | Security and data practice evidenced (≥ 4). |
| `legal` | Data protection, contracts, procurement awareness (≥ 1). | Contract and procurement review at the gate (≥ 2). |

## 4. Role development paths

Authored development paths from the recorded baseline (`§2`) toward the Stage 1 mapping (`§3`).
These are **targets to be adopted** through a dated `architecture.skills_assess` call; they are
not a measured proficiency and nothing here asserts a score has been achieved.

| Role | Recorded baseline (weakest first) | Development path (target) |
|---|---|---|
| programme architect (maintainer sessions under the owner's authority) | legal 1, business 2, programme_management 2 | business 2→3 (business linkage), programme_management 2→3 (portfolio/runway), legal 1→2 (contract review); architecture 5 and technical 5 are the role's anchor. |
| maintainer sessions (AI) | legal 0, business 1, programme_management 1, architecture 3 | business 1→2, programme_management 1→2, legal 0→1, architecture 3→4; it_knowledge 5 and technical 5 hold. |
| sponsor / owner | technical 1, legal 1, architecture 3 | legal 1→2, technical 1→2, architecture 3→3 (the sponsor relies on the architect for modelling); business 5 and general 5 are the role's anchor. |
| outside contributor | programme_management 0, general 1, business 1, architecture 1 | general 1→2, business 1→2, architecture 1→2, programme_management 0→1 before holding an architecture role. |
| business change manager (unstaffed) | all 0 | fill the position; first assessment at Stage 1: business 3, general 3, programme_management 2, architecture 1, it_knowledge 1, legal 1, technical 0. |
| programme manager (unstaffed) | all 0 | fill the position; first assessment at Stage 1: general 3, programme_management 4, business 2, it_knowledge 2, architecture 1, technical 1, legal 1. |

## 5. Both architecture surfaces

The two surfaces where conveyor runs architecture work are scored by this same framework; neither
has a second skills store.

| Surface | Roles / skills | State against the seven categories |
|---|---|---|
| **Claude Code harness skills/agents** (repo `.claude/skills` 40, `.claude/agents` 4; global `~/.claude/skills` ~126, `~/.claude/agents` 51) | role playbooks: `programme-architect`, `solution-architect`, `archimate-modeller`, `uml-modeller`, `bpmn-modeller`, `pmo-lead`, `programme-manager`, `quality-manager`, `standards-author`, `benefits-manager`, `business-analyst`, `project-manager`, `release-manager`, `operations`, `kanban-coach`, `kata`, the line-management playbooks `strategic-architect`, `enterprise-architect`, `domain-architect`, `system-architect` and `strategy-architect`; and the five Preliminary harness skills `architecture-maturity`, `architecture-rcda`, `architecture-board-operation`, `artifact-taxonomy`, `principles-author` (#3156) | the harness skills are role playbooks and topic playbooks, **harness-only** (`docs/plans/inception/agent-layer/harness-role-skills.md`) and carry no `job_catalogue` claim. The five Preliminary skills cover maturity and the Skills Framework, RCDA, architecture Board operation, taxonomy/metadata and principles authoring; the `strategy-architect` playbook is installed in `.claude/skills` with the line-management playbooks (`scripts/check-skills.py --check`: 40 skills / 4 agents, 0 failures), and its live skills assessment and adoption are not claimed. The global skills `governance-management` (governance bodies and forums, explicitly naming `architecture_board` and `architecture.board_open|list|get|decide|sit_open|sit_decide` in its procedure text) and `compliance-exceptions-waivers` carry the governance mechanics generically; the repo skills own the Preliminary practice. Each new skill's `CLAUDE.md` § Roles row is owner-applied per R-08 and recorded in the disposition doc. |
| **Conveyor runtime agent layer** (38 roles in `seed/role-dispositions.json`: 21 bound, 5 governance-only, 12 standby; `scripts/check-agent-wiring.py` asserts 21/5/12) | architecture-relevant bound roles include the line-management `strategic_architect`, `enterprise_architect`, `domain_architect`, the change-management `programme_architect`, `solution_architect`, `system_architect` (architecture role split and runtime activation, 2026-12-22), `architect`, `programme_manager`, `quality_manager`, `risk_manager`, `benefits_manager`, `business_analyst`, `project_manager`, `reviewer`; governance-only: `board`, `bcm`, `sponsoring_group`, `sro`, `architecture_board`; standby: 12 catalogue identities | the runtime holds the roles and dispositions and the seeded grants now name the Preliminary actions (`architect`, `solution_architect`, `reviewer`, `quality_manager`); `architect`'s escalation of approval authority agrees with its grants (no approve actions; Board decisions owned by the Board target/reviewer path), and every role-text escalation target resolves to a runtime role or job (`architecture_board`, `programme_architect` added by #3156). **The runtime owner of the maturity and skills assessments is `architect`** (the seeded role in `seed/organisation.json` that holds the maturity/skills grants; never a person or an approval). `architecture_skill_assessment.(tenant_id, job_key)` now references `job_catalogue` (composite FK `NOT VALID`, migration 0236) and `architecture.skills_assess` requires a catalogue `job_key` with a matching `role` (its `job_key` or title), refusing unknown/mismatched input with a typed 422; the assessment tables carry `owner_role` defaulting to `architect`, and legacy free-text rows stay readable. The six assessed roles (`§2`) are the recorded ones; the bound runtime roles are not yet assessed. |

**Gaps recorded, not concealed:** (1) the harness skills are not assessed and are not `job_catalogue`
positions; (2) the `architecture_skill_assessment` `role` / `job_key` link to `job_catalogue` and
the `owner_role` column are present in the code and migration 0236, pending deployment and live
proof (no live validation receipt is claimed; legacy rows remain readable); (3) no dated skills
assessment has been adopted for the bound runtime roles; (4) the `strategy-architect`, `enterprise-architect` and line-management role playbooks exist in the repo harness (`.claude/skills`; `scripts/check-skills.py --check`: 40 skills / 4 agents, 0 failures) as harness-only skills, but none is assessed or adopted live.

## 6. Instrument and evidence

| Aspect | Where |
|---|---|
| Schema (7 categories, role, job_key, proficiency 0–5) | `migrations/0054_architecture.sql:338-360` |
| Catalogue link and runtime owner | `migrations/0285_skill_assessment_links.sql`: composite FK `architecture_skill_assessment.(tenant_id, job_key) → job_catalogue.(tenant_id, job_key)` `NOT VALID` (legacy rows readable); `owner_role` default `architect` (non-blank CHECK) on `architecture_skill_assessment` and `architecture_maturity` |
| Runtime owner | `architect` (seeded role in `seed/organisation.json`; code constant `ASSESSMENT_OWNER_ROLE = "architect"`; never a person or an approval) |
| Domain vocabulary | `crates/domain/src/architecture.rs` `SKILL_CATEGORIES` |
| Actions | `architecture.skills_assess`, `architecture.skills_list` (`crates/actions/src/architecture.rs`) |
| Test proving a role and its categories are required | `crates/api/tests/architecture_capability.rs::a_skills_assessment_names_its_role` |
| Catalogue-link, refusal, legacy-readable and owner-role test | `crates/api/tests/architecture_capability.rs::a_skills_assessment_links_its_role_and_job_key_to_the_catalogue` (valid catalogue job_key links; unknown/empty `job_key` and mismatched `role` refused 422 naming the field; legacy free-text row readable; `owner_role` defaults to `architect`) |
| Recorded baseline receipt | `docs/evidence/t9-live/architecture-reads-20261210T194140Z.json` (`skills_list`) |
| Harness role-skill disposition | `docs/plans/inception/agent-layer/harness-role-skills.md` |
