---
document: architecture/owner-decisions-2026-12-27
version: 1
status: current
owner: programme-owner (decided 2026-12-27)
prepared_by: delivery session issue #4157
review_date: 2027-01-15
category: programme-governance
programme: conveyor buildout
related_project: P0, T9
rationale: the owner's 27 programme decisions of 2026-12-27 recorded in-tree with the verbatim answers and the structural consequences applied to the A3 plan, the A2 trace matrix and the capability model.
---

# Owner decisions — 2026-12-27

The owner answered the 27 pending programme decisions on 2026-12-27 (interview record). This
document records each decision verbatim, the disposition or structure each answer changes, and
the derived placements flagged for A4 confirmation. The acceptance signature in
`docs/plans/architecture/a4-owner-decision-request-2026-12-26.md` §4 remains unsigned; no `owner`,
`approved_by` or `SRO` value is recorded here.

## 1. The 27 decisions

| Decision | Owner answer (2026-12-27) |
|---|---|
| `OD-01` | Keep GEMBA-WALK in scope, tranche 0 |
| `OD-14` | Confirm M2 in tranche 1 (C-02) |
| `OD-22` | Resume M6 in tranche 3 |
| `OD-27` | Confirm the five ARCH-* projects in tranche 0 |
| `OD-33` | Keep SAFe 6.0 conformance under T10, tranche 4 |
| `OD-34` | New capability C-23 (research) |
| `OD-35` | Fold Strategy contract into M8 / C-18 |
| `OD-36` | New capability C-24 (HR staffing) |
| `OD-37` | Fold conversation surface / principal presence into GEMBA-WALK |
| `OD-38` | Own project under C-04 (prompt-parts loop) |
| `OD-39` | Fold marketing/GTM core into M4 / C-10 |
| `OD-40` | Register all architecture companion items |
| `OD-41` | Record conveyor-replaces-fr/n8n/kanban/w2v as an in-tree scope decision |
| `OD-42` | No retirement — MinIO stays in scope (REVERSES the A3-recorded retire disposition; the record must carry the reversal) |
| `OD-43` | Record tenant-only licences, map to T11 / C-07 |
| `OD-44` | Confirm broad MCP grant surface (narrowing declined) |
| `DEC-M3-DEFERRAL` | Open M3 now — needs its own design/requirements session (precondition); prior sales implementation re-architected |
| `DEC-M7` | Narrow M7 to non-render (video/render deferred until M5V proves parity) |
| `DEC-W1` | Build W1 in tranche 6 |
| `DEC-ASSET` | Build ASSET in tranche 6 |
| `DEC-ORPHAN-WBS` | Re-home the 9 orphan phases to owning project M5V (owner-confirmed 2026-12-27) |
| `DEC-PROBES` | Register the 3 untranched snapshot rows as projects (need tranche, WBS and owner — derive from A3 and flag for confirmation) |
| `ADR-0043-1` | One Projects v2 board per project |
| `ADR-0043-2` | Required work-package anchor issue |
| `ADR-0043-3` | wp/<project-key>-<wp8>-<slug> branch convention |
| `ADR-0043-4` | GitHub App org Projects permission |
| `ADR-0043-5` | Merge queue HEADGREEN/build-1 + Claude architect agent signs ADR adoption |

## 2. Structural consequences applied (derived, flagged for A4 confirmation)

| Decision | Change in the plan / trace matrix / capability model |
|---|---|
| `OD-34` | New capability **C-23 Research** (`measurement_data`), canonical owner and delivering project `RESEARCH` (derived tranche 7), requirement `RQ-15`. |
| `OD-36` | New capability **C-24 HR staffing** (`organisation_governance`), delivered by `GEMBA-WALK` (tranche 0), requirement `RQ-16`. |
| `OD-38` | New project `PROMPT-PARTS` under C-04 (derived tranche 9), scenarios `PROMPT-PARTS.1`. |
| `DEC-PROBES` | The 3 untranched snapshot rows are registered as projects: `BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING` (C-10, tranche 0, owner BLOG-PROGRAMME); `OPENPLANNER-V2-DEMO-PACKAGE-ASSE` (C-04, tranche 4, owner T18); `PROCESS-FLOW-PROBE-2026-12-24` (C-04, tranche 8, owner S13). |
| `DEC-ORPHAN-WBS` | The 9 orphan WBS phases are re-homed to owning project `M5V` (owner-confirmed 2026-12-27). |
| `DEC-M7` | M7 is narrowed to non-render; video/render retirement is deferred until M5V proves parity. |
| `DEC-M3-DEFERRAL` | M3 opens now; C-11 Sales is active; M3 needs its own design/requirements session (precondition); the prior sales implementation is re-architected. |
| `OD-42` | Reverses the A3-recorded `retire` disposition: MinIO stays in scope (C-16). |
| `OD-33`, `OD-35`, `OD-37`, `OD-39`, `OD-43`, `OD-40` | Folded to T10 / C-01+C-20, M8 / C-18, GEMBA-WALK / C-04, M4 / C-10, T11 / C-07, and the five ARCH-* projects. |
| `OD-41` | The 2026-11-17 ruling — conveyor replaces fr, n8n, kanban and w2v and the legacy applications do not return — is recorded as an in-tree scope decision (C-16, C-17). |

### OD-41 scope decision

The legacy applications `fr`, `n8n`, `kanban` and `w2v` are replaced by conveyor: their functions
are absorbed into conveyor (C-16 Knowledge and memory, C-17 Agent integration) and the legacy
applications do not return. This is the in-tree record of the owner ruling of 2026-11-17.

### ADR-0043-5 application (2026-12-27)

The merge-queue ruleset 27178695 (`main`, only the `merge_queue` rule) was moved on 2026-12-27
from `grouping_strategy: ALLGREEN` / `max_entries_to_build: 3` to `grouping_strategy: HEADGREEN` /
`max_entries_to_build: 1`; every other parameter is unchanged (`merge_method: SQUASH`,
`min_entries_to_merge: 3`, `min_entries_to_merge_wait_minutes: 10`, `max_entries_to_merge: 5`,
`check_response_timeout_minutes: 300`). The before/after ruleset JSON and the rollback values
(ALLGREEN / `max_entries_to_build: 3`) are recorded on #2917; the in-tree CI-flow record
(`docs/plans/03-DELIVERY.md` § CI budget, the `conveyor-ci-flow` and `queue-operations` skills)
names the live tuple.

## 3. Derived placements flagged for A4 confirmation

- Owning project of the re-homed 9 orphan phases: `M5V` (owner-confirmed 2026-12-27; the earlier derived owner T9 is superseded).
- Tranche, WBS and owner of the 3 registered probe rows: derived from the A3 plan as named in §2.
- Tranche of the new `RESEARCH` project: 7; of `PROMPT-PARTS`: 9.

## 4. Scenarios for the projects registered by these decisions

```gherkin
Feature: the projects registered by the 2026-12-27 owner decisions carry acceptance scenarios

  @verify=RESEARCH.1
  Scenario: the RESEARCH project delivers C-23 and is traced to RQ-15
    Given the owner decision OD-34 of 2026-12-27
    When the A3 plan and A2 trace matrix are read
    Then RESEARCH is a project with primary capability C-23, requirement RQ-15 and a WBS skeleton

  @verify=PROMPT-PARTS.1
  Scenario: PROMPT-PARTS is a project under C-04
    Given the owner decision OD-38 of 2026-12-27
    When the A3 plan and A2 trace matrix are read
    Then PROMPT-PARTS is a project with primary capability C-04 and a WBS skeleton

  @verify=BLOG-B-023.1
  Scenario: the BLOG-B-023 snapshot row is registered as a C-10 project
    Given the owner decision DEC-PROBES of 2026-12-27
    When the A3 plan is read
    Then BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING is a traced project in tranche 0 under C-10

  @verify=OPENPLANNER-V2-DEMO.1
  Scenario: the OPENPLANNER-V2-DEMO-PACKAGE-ASSE snapshot row is registered as a C-04 project
    Given the owner decision DEC-PROBES of 2026-12-27
    When the A3 plan is read
    Then OPENPLANNER-V2-DEMO-PACKAGE-ASSE is a traced project in tranche 4 under C-04

  @verify=PROCESS-FLOW-PROBE.1
  Scenario: the PROCESS-FLOW-PROBE-2026-12-24 snapshot row is registered as a C-04 project
    Given the owner decision DEC-PROBES of 2026-12-27
    When the A3 plan is read
    Then PROCESS-FLOW-PROBE-2026-12-24 is a traced project in tranche 8 under C-04
```

## 5. OD-49 — REMED — Programme remediation (owner decision 2026-12-27)

The owner's verbatim decision of 2026-12-27: **"record the REMED project as an owner decision"**.
It approves the `REMED — Programme remediation` project proposed in PR #4225 (issue #4212,
branch `issue/4212-remediation-pr-board-map`): tranche 0 (Foundations and work-package
completion), capability C-04 (Work-package completion), requirement RQ-01, ADM phase g / plateau
hld, and 11 work packages — one per open remediation PR stream (branch-model, lineage, board,
titles, rulesets, studio, decisions-record, claude-setup, seed, wave2, reaudit) — with readable
titles `T0 - Foundations and work-package completion - REMED - Programme remediation - WP<n> -
<WPName> - <wp8>`.

| Decision | Owner answer (2026-12-27) |
|---|---|
| `OD-49` | Record the REMED project as an owner decision — REMED — Programme remediation, tranche 0, C-04, 11 work packages |

### Structural consequences applied (OD-49)

- **A3 plan** (`docs/plans/architecture/a3-remediation-plan.json`): project `REMED` (id
  `69eb632f-13e3-5e37-9197-aaf76909898d`, capability C-04, requirement RQ-01, benefits none,
  declared outputs none — `output_class: none`, ADM phase g / plateau hld, mandatory artefact
  `compliance_review`) in tranche 0; 2 phase nodes, 11 work packages (WP0–WP10) and 1 deliverable
  node, ids allocated deterministically by the plan's uuid5 scheme (namespace
  `41572027-0000-5000-8000-000000000001`, labels `project-REMED`, `phase-arch-REMED`,
  `phase-delivery-REMED`, `wp-REMED-<stream>`, `deliverable-REMED`); scenarios REMED.1–REMED.11.
- **A2 trace matrix** (`docs/plans/architecture/a2-trace-matrix.json`): project `REMED` in
  `projects`, in C-04's `projects` / `primary_projects` / `model_delivered_by`, in RQ-01 / RQ-05 /
  RQ-11 `projects` and in the C-04 trace rows; `scope.projects` 85 → 86.
- **Capability model** (`docs/plans/architecture/capability-model.md`): `REMED` added to C-04's
  Delivered-by column.
- **Owner-direction register** (`docs/plans/owner-direction-register-2026-12-26.md`): row OD-49
  (disposition `new-requirement`, CR-OD-49, capability C-04, project REMED, slot 0, confirm
  `decided`); 49 rows (32 folded, 17 decided).

| WP | Stream | WP name | Work-package id | Readable title |
|---:|---|---|---|---|
| WP0 | `branch-model` | Branch and merge hierarchy (ADR 0044) | `2cce8537-4a0d-5c0a-9510-be17b88edbeb` | `T0 - Foundations and work-package completion - REMED - Programme remediation - WP0 - Branch and merge hierarchy (ADR 0044) - 2cce8537` |
| WP1 | `lineage` | Work-package PR lineage (ADR 0043) | `0f0df3f4-8283-598f-b18f-edad3e0e2b50` | `T0 - Foundations and work-package completion - REMED - Programme remediation - WP1 - Work-package PR lineage (ADR 0043) - 0f0df3f4` |
| WP2 | `board` | Programme board and truth surface | `43873513-5cd2-5bf1-8c80-bf9f6b0dceca` | `T0 - Foundations and work-package completion - REMED - Programme remediation - WP2 - Programme board and truth surface - 43873513` |
| WP3 | `titles` | Readable work-package and task titles | `1327bfd7-b9fb-59c3-bd07-19cd7a4df203` | `T0 - Foundations and work-package completion - REMED - Programme remediation - WP3 - Readable work-package and task titles - 1327bfd7` |
| WP4 | `rulesets` | Merge-queue ruleset HEADGREEN | `57785091-e93e-5ecf-83f0-44f5239f76f3` | `T0 - Foundations and work-package completion - REMED - Programme remediation - WP4 - Merge-queue ruleset HEADGREEN - 57785091` |
| WP5 | `studio` | Studio programme plan | `a1fbd666-fe7b-51cc-9408-9f396d47267a` | `T0 - Foundations and work-package completion - REMED - Programme remediation - WP5 - Studio programme plan - a1fbd666` |
| WP6 | `decisions-record` | Owner decisions and A4 re-baseline record | `f4bf0a0d-02e2-5a84-8e11-522344c874ce` | `T0 - Foundations and work-package completion - REMED - Programme remediation - WP6 - Owner decisions and A4 re-baseline record - f4bf0a0d` |
| WP7 | `claude-setup` | Claude Code setup | `84139457-47ab-5ce6-9025-16c1afe6ad05` | `T0 - Foundations and work-package completion - REMED - Programme remediation - WP7 - Claude Code setup - 84139457` |
| WP8 | `seed` | Seed, ledger and issue registry | `f7daa35f-156b-5c1a-ae5b-9893143f19d0` | `T0 - Foundations and work-package completion - REMED - Programme remediation - WP8 - Seed, ledger and issue registry - f7daa35f` |
| WP9 | `wave2` | Wave-2 acceptance truth | `c6b5e8f5-05e9-5ebf-a9dc-868ab2668c2e` | `T0 - Foundations and work-package completion - REMED - Programme remediation - WP9 - Wave-2 acceptance truth - c6b5e8f5` |
| WP10 | `reaudit` | Re-audit of claimed and closed units | `73b28e9b-9740-5246-971e-34b84a695a86` | `T0 - Foundations and work-package completion - REMED - Programme remediation - WP10 - Re-audit of claimed and closed units - 73b28e9b` |

### Scenarios for the REMED project (OD-49)

```gherkin
Feature: the REMED — Programme remediation work packages admitted by OD-49 (2026-12-27)

  @verify=REMED.1
  Scenario: WP0 — the branch and merge hierarchy work package (ADR 0044)
    Given the owner decision OD-49 of 2026-12-27
    When the A3 plan is read
    Then REMED carries the work package for the branch and merge hierarchy (ADR 0044) in tranche 0 under C-04

  @verify=REMED.2
  Scenario: WP1 — the work-package PR lineage work package (ADR 0043)
    Given the owner decision OD-49 of 2026-12-27
    When the A3 plan is read
    Then REMED carries the work package for the work-package PR lineage (ADR 0043) in tranche 0 under C-04

  @verify=REMED.3
  Scenario: WP2 — the programme board and truth surface work package
    Given the owner decision OD-49 of 2026-12-27
    When the A3 plan is read
    Then REMED carries the programme board and truth surface work package in tranche 0 under C-04

  @verify=REMED.4
  Scenario: WP3 — the readable work-package and task titles work package
    Given the owner decision OD-49 of 2026-12-27
    When the A3 plan is read
    Then REMED carries the readable work-package and task titles work package in tranche 0 under C-04

  @verify=REMED.5
  Scenario: WP4 — the merge-queue ruleset HEADGREEN work package
    Given the owner decision OD-49 of 2026-12-27
    When the A3 plan is read
    Then REMED carries the merge-queue ruleset HEADGREEN work package in tranche 0 under C-04

  @verify=REMED.6
  Scenario: WP5 — the studio programme plan work package
    Given the owner decision OD-49 of 2026-12-27
    When the A3 plan is read
    Then REMED carries the studio programme plan work package in tranche 0 under C-04

  @verify=REMED.7
  Scenario: WP6 — the owner decisions and A4 re-baseline record work package
    Given the owner decision OD-49 of 2026-12-27
    When the A3 plan is read
    Then REMED carries the owner decisions and A4 re-baseline record work package in tranche 0 under C-04

  @verify=REMED.8
  Scenario: WP7 — the Claude Code setup work package
    Given the owner decision OD-49 of 2026-12-27
    When the A3 plan is read
    Then REMED carries the Claude Code setup work package in tranche 0 under C-04

  @verify=REMED.9
  Scenario: WP8 — the seed, ledger and issue registry work package
    Given the owner decision OD-49 of 2026-12-27
    When the A3 plan is read
    Then REMED carries the seed, ledger and issue registry work package in tranche 0 under C-04

  @verify=REMED.10
  Scenario: WP9 — the wave-2 acceptance truth work package
    Given the owner decision OD-49 of 2026-12-27
    When the A3 plan is read
    Then REMED carries the wave-2 acceptance truth work package in tranche 0 under C-04

  @verify=REMED.11
  Scenario: WP10 — the re-audit of claimed and closed units work package
    Given the owner decision OD-49 of 2026-12-27
    When the A3 plan is read
    Then REMED carries the re-audit of claimed and closed units work package in tranche 0 under C-04
```
