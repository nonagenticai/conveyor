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
