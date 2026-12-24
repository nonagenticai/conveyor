---
document: architecture/evidence/skills-assessment-2026-12-22
status: live-pending
prepared: 2026-12-22
framework: docs/plans/architecture/preliminary/architecture-skills-framework.md
harness: scripts/ci/tests/arch_skills_assessment.sh
adoption_action: architecture.skills_assess
adoption_status: pending
board_owner_adoption: pending
---

# Prepared architecture skills assessment — bound architecture roles and architecture harness skills (2026-12-22)

**Prepared evidence pack only — not a live assessment.** No `architecture_skill_assessment` row is
written by this pack, no approval or owner row is written, and no proficiency is claimed as
measured. Live adoption through `architecture.skills_assess` is **pending** and the decision is
**Board/owner-pending**. The machine-readable rows are in
[`assessment.json`](assessment.json); the static harness is
[`scripts/ci/tests/arch_skills_assessment.sh`](../../../../scripts/ci/tests/arch_skills_assessment.sh)
(`@verify=SKLAS.1`, `@verify=SKLAS.2`).

## 1. Gap statement and scope

The gap this pack prepares evidence for is recorded in the Architecture Skills Framework §5
(`docs/plans/architecture/preliminary/architecture-skills-framework.md:100-105`, "Gaps recorded,
not concealed"):

- gap (1) (`:100`): "the harness skills are not assessed and are not `job_catalogue` positions";
- gap (3) (`:103`): "no dated skills assessment has been adopted for the bound runtime roles".

The six active bound runtime architecture roles are defined in
`docs/plans/architecture/architecture-roles-and-capabilities.md:42-52` and disposed `bound` in
`seed/role-dispositions.json`:

`strategic_architect`, `enterprise_architect`, `domain_architect`, `programme_architect`,
`system_architect`, `solution_architect`.

The harness surface assessed here is the 15 architecture harness skill playbooks (repo
`.claude/skills/`): the six role playbooks (`strategic-architect`, `enterprise-architect`,
`domain-architect`, `programme-architect`, `system-architect`, `solution-architect`), the three
modelling playbooks (`archimate-modeller`, `uml-modeller`, `bpmn-modeller`),
`strategy-architect`, and the five Preliminary harness skills (`architecture-maturity`,
`architecture-rcda`, `architecture-board-operation`, `artifact-taxonomy`, `principles-author`,
#3156). They are harness-only and make no `job_catalogue` claim
(`docs/plans/inception/agent-layer/harness-role-skills.md:49-52`). Other harness role playbooks
(e.g. `programme-manager`, `pmo-lead`, `quality-manager`) are outside this pack and remain under
gap (1).

## 2. What is prepared

`assessment.json` carries **21 rows × 7 categories = 147 cells** (`6` bound roles + `15` harness
skills). The seven category keys are taken from the domain vocabulary
(`crates/domain/src/architecture.rs:58-66`, `SKILL_CATEGORIES`) and the schema
(`migrations/0054_architecture.sql:344-347`): `general`, `business`, `architecture`,
`programme_management`, `it_knowledge`, `technical`, `legal`. The scale is 0–5
(`migrations/0054_architecture.sql:347`; labels `none, initial, under development, defined,
managed, measured`, `docs/plans/architecture/preliminary/architecture-maturity-model.md:56`).

Every cell is one of:

- **proposed** — an integer 0–5 with a committed `citation` (`file:line`) and a `basis` string;
  a *proposed draft level for Board/owner adoption*, derived from the role's committed charter,
  allowlist, skill or procedure ownership under the rubric below. It is **not** a measured
  proficiency and must not be recorded as one;
- **GAP** (or `unmeasured`) — `level: null`, a committed `citation` and a `reason`: no committed
  scope evidence exists for that category; it is not guessed.

The rubric (also in `assessment.json` `rubric`) is a draft for adoption: `1` awareness (named
input/constraint), `2` contributes under a named seat/procedure with bounded read/input duties,
`3` owns a procedure or artefact in the category with write grants, `4` owns the category's
standard or several procedures/gates, `5` category anchor (not proposed here; requires measured
evidence).

Counts: **114 proposed cells, 33 GAP cells**. No cell is marked live or measured. Every row carries
the committed role/skill citation (`seed/organisation.json`, `seed/role-dispositions.json`,
`.claude/skills/<skill>/SKILL.md`, `docs/plans/inception/agent-layer/harness-role-skills.md`).

### Proposed levels (draft; `GAP` = explicit unmeasured)

| Row | Kind | general | business | architecture | programme_management | it_knowledge | technical | legal |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| `strategic_architect` | bound_role | 3 | 4 | 4 | 2 | 3 | GAP | GAP |
| `enterprise_architect` | bound_role | 3 | 3 | 4 | 3 | 4 | GAP | 2 |
| `domain_architect` | bound_role | 2 | 2 | 3 | 2 | 3 | GAP | GAP |
| `programme_architect` | bound_role | 3 | 2 | 4 | 4 | 3 | 2 | 2 |
| `system_architect` | bound_role | 2 | GAP | 3 | 2 | 3 | 3 | GAP |
| `solution_architect` | bound_role | 3 | 2 | 4 | 3 | 3 | 3 | 2 |
| `programme-architect` | harness_skill | 3 | 2 | 4 | 4 | 3 | 2 | 2 |
| `solution-architect` | harness_skill | 3 | 2 | 4 | 3 | 3 | 3 | 2 |
| `strategic-architect` | harness_skill | 3 | 4 | 4 | 2 | 3 | GAP | GAP |
| `enterprise-architect` | harness_skill | 3 | 3 | 4 | 3 | 4 | GAP | 2 |
| `domain-architect` | harness_skill | 2 | 2 | 3 | 2 | 3 | GAP | GAP |
| `system-architect` | harness_skill | 2 | GAP | 3 | 2 | 3 | 3 | GAP |
| `archimate-modeller` | harness_skill | 2 | GAP | 4 | GAP | 3 | 2 | GAP |
| `uml-modeller` | harness_skill | 2 | GAP | 4 | GAP | 3 | 2 | GAP |
| `bpmn-modeller` | harness_skill | 2 | 3 | 3 | GAP | 2 | 2 | GAP |
| `strategy-architect` | harness_skill | 2 | 4 | 4 | 2 | 3 | GAP | GAP |
| `architecture-maturity` | harness_skill | 2 | 2 | 2 | 2 | 2 | GAP | GAP |
| `architecture-rcda` | harness_skill | 2 | 2 | 3 | 3 | 2 | 2 | GAP |
| `architecture-board-operation` | harness_skill | 3 | GAP | 3 | 3 | 2 | GAP | 2 |
| `artifact-taxonomy` | harness_skill | 2 | 2 | 4 | 2 | 3 | GAP | GAP |
| `principles-author` | harness_skill | 2 | 2 | 3 | 2 | 2 | GAP | GAP |

### GAPs (explicitly unmeasured, never guessed)

- `technical` is GAP for the line-management roles (`strategic_architect`, `enterprise_architect`,
  `domain_architect`) and for the topic playbooks without engineering/security/data-exchange scope
  (`archimate-modeller` is bounded to XMI/render, `architecture-maturity`, `architecture-board-operation`,
  `artifact-taxonomy`, `principles-author`, `strategy-architect`).
- `legal` is GAP where no contract/compliance/data-protection scope is evidenced
  (`strategic_architect`, `domain_architect`, `system_architect`, modellers, `strategy-architect`,
  `architecture-maturity`, `architecture-rcda`, `artifact-taxonomy`, `principles-author`);
  it is proposed `2` only where contract/waiver/compliance duties are committed
  (`enterprise_architect`, `programme_architect`, `solution_architect`, `architecture-board-operation`).
- `business` is GAP for `system_architect`/`system-architect` and the three modellers
  (`archimate-modeller`, `uml-modeller`, `bpmn-modeller` is proposed `3` for business process
  flows); `programme_management` is GAP for modellers and `bpmn-modeller`.

## 3. Live adoption — what is NOT claimed

- **No live assessment row.** The recorded `architecture.skills_assess` write action
  (`crates/actions/src/architecture.rs`, `name = "architecture.skills_assess"`) requires a
  non-empty `job_key` present in `job_catalogue` and a `role` matching the catalogue `job_key` or
  title, plus all seven categories (`crates/store/src/architecture.rs` `assess_skills_tx`; tests
  `crates/api/tests/architecture_capability.rs:316,358`). None has been invoked by this pack.
- **Bound roles await a dated adoption.** Five of the six bound role texts carry `agent_id: null`
  (live-pending) in `docs/evidence/agent-wiring/role-text.json` (`:766`, `:829`, `:909`, `:979`,
  `:1055`); `solution_architect` is bound (`:705`). No skills assessment exists for any of the six
  (framework gap (3), `architecture-skills-framework.md:103`).
- **Harness skills cannot be recorded by the current instrument.** They are harness-only and not
  `job_catalogue` positions (framework gap (1), `architecture-skills-framework.md:100`;
  `harness-role-skills.md:49-52`), so `architecture.skills_assess` cannot record them today; a
  Board/owner decision on the instrument is pending.
- **Prepared, not adopted.** The proposed levels are draft targets for the Board/owner; the runtime
  owner is `architect` (`ASSESSMENT_OWNER_ROLE`, `migrations/0281_skill_assessment_links.sql:19`);
  no approval, owner or decision row is written here. Live adoption via
  `architecture.skills_assess` stays **live-pending**.

## 4. Harness

`bash scripts/ci/tests/arch_skills_assessment.sh SKLAS.1` and `SKLAS.2` (static, no network, no
clock, no database; reads committed source only; unknown scenario exits 2):

- **SKLAS.1** checks the pack shape: README frontmatter (`status: live-pending`), JSON schema and
  status, the six bound roles (present in seed dispositions as `bound`, active in
  `seed/organisation.json`, in `seed/role-agents.json`, with their `.claude/skills/` playbook), the
  fifteen harness skills (with playbooks and harness-role-skills rows), all seven categories from
  `SKILL_CATEGORIES` per row, every citation resolving to a committed file and a non-empty line,
  and no live or approval claim.
- **SKLAS.2** checks the honesty rules: GAP/unmeasured cells exist and carry `level: null` with a
  reason, live-pending wording in README and JSON, and fail-closed negative fixtures tampering the
  pack in memory — dropped citation, live-verified upgrade, invented approval row, missing role,
  missing category — each refused for the intended reason.

Gherkin acceptance (the harness scenarios):

```gherkin
Feature: Prepared architecture skills assessment evidence pack

  @verify=SKLAS.1
  Scenario: The prepared pack has the required shape and grounded citations
    Given the skills-assessment-2026-12-22 pack under docs/evidence/architecture-buildout
    When the harness checks frontmatter, roles, harness skills, categories and citations
    Then the six bound roles and fifteen harness skills each carry all seven categories
    And every citation resolves to a committed file and line and no live or approval claim is present

  @verify=SKLAS.2
  Scenario: The pack marks GAPs and stays live-pending under tampering
    Given the prepared pack marked live-pending
    When the harness checks honesty rules and tampers dropped-citation, live-verified,
    invented-approval and missing-role-or-category copies in memory
    Then GAP cells carry no guessed level and live-pending wording is present
    And each tampered copy is refused for its intended reason
```

## 5. Peer doc update (for the owner of the skills framework — not applied here)

`docs/plans/architecture/preliminary/architecture-skills-framework.md` is peer-owned and was not
edited. The exact line the peer can update is §5 `Gaps recorded, not concealed` (`:100-105`),
specifically after gap (3) at line `:103-104` ("no dated skills assessment has been adopted for the
bound runtime roles"). Proposed replacement sentence:

> (3) no dated skills assessment has been adopted for the bound runtime roles — a prepared
> evidence pack (not adopted, live-pending, Board/owner-pending) is at
> `docs/evidence/architecture-buildout/skills-assessment-2026-12-22/` (harness
> `scripts/ci/tests/arch_skills_assessment.sh`, `@verify=SKLAS.1`/`SKLAS.2`); live adoption via
> `architecture.skills_assess` remains pending;

## 6. Files in this pack

- `docs/evidence/architecture-buildout/skills-assessment-2026-12-22/README.md` — this design note.
- `docs/evidence/architecture-buildout/skills-assessment-2026-12-22/assessment.json` — 21 rows × 7 categories, status `live-pending`, proposed levels with committed citations and explicit GAPs; no approval/owner row.
- `scripts/ci/tests/arch_skills_assessment.sh` — static harness scenarios `SKLAS.1`, `SKLAS.2`.

## 7. Commands run

| Command | Exit code | Result |
|---|---:|---|
| `bash scripts/ci/tests/arch_skills_assessment.sh SKLAS.1` | 0 | `ok: SKLAS.1 arch skills assessment scenario passed` |
| `bash scripts/ci/tests/arch_skills_assessment.sh SKLAS.2` | 0 | `ok: SKLAS.2 arch skills assessment scenario passed` |
| `bash scripts/ci/early-gate.sh` | 0 | early-gate passed |
| `git diff --check` | 0 | clean |
