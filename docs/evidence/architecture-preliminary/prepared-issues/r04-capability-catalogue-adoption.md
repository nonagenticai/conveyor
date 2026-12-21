<!-- opened on GitHub 2026-12-21 as conveyor#3298 (owner-approved) -->
---
document: evidence/architecture-preliminary/prepared-issues/r04-capability-catalogue-adoption
version: 1
status: opened
held: opened on GitHub 2026-12-21 as conveyor#3298 (owner-approved)
opened_issue: 3298
category: issue-body
related_issue: 3117
issue_title: "[ARCH] Adopt the full capability catalogue C-01…C-22 (22 defined, 21 active, C-11 DEFERRED until M3) — R-04"
rationale: prepared GitHub issue body for the R-04 full capability catalogue adoption (conveyor#3117 DBT.4); opened on GitHub 2026-12-21 as conveyor#3298 with owner approval.
---

# [ARCH] Adopt the full capability catalogue C-01…C-22 (22 defined, 21 active, C-11 DEFERRED until M3) — R-04

> **Status: opened on GitHub as this issue on 2026-12-21 (owner-approved architecture buildout session).** Owner decision R-04 (2026-12-19) requires
> the full capability catalogue to be adopted through a dedicated GitHub issue; this is the
> prepared body. Duplicate check (read-only `gh issue list --state open --search 'capability
> catalogue adopt R-04'`, 2026-12-21): no existing open issue covers this adoption (#3117 is the
> parent unit, #3150 C-U0 is the capability reconciliation, #3151 C-U9 is the model core).

## Goal

Adopt the full conveyor business capability catalogue **C-01…C-22** — **22 defined**, **21 active**
(**C-01…C-10**, **C-12…C-22**; **C-11 DEFERRED until M3 opens per R-11**) — the 7 L1 default
capability domains and the "one definition, two usages" rule, with adoption date **2026-12-19**.

## Source

- `docs/conveyor-strategy-architecture-2026-12-19/DECISION-REGISTER.md` §1 R-04 and R-11; §1a
  (owner outcomes 2026-12-19: R-04 qualification — adoption proceeds with a dedicated GitHub issue,
  C-11 still excluded until M3; R-11 — exclude C-11 until M3 opens).
- `docs/conveyor-strategy-architecture-2026-12-19/00-decisions/02-capability-catalogue-decision.md`
  §3a (C-01…C-22 definitions), §3b (trace links), §3d (three capability notions; one definition,
  two usages; 7 L1 default domains).
- `docs/conveyor-strategy-architecture-2026-12-19/TRACEABILITY.md` (b) C-01…C-22 → domain,
  VS/stage, GO/OUT, AP, consumer.
- `docs/conveyor-strategy-architecture-2026-12-19/03-sources/06-framework-application.md` Table B
  #9 (capability heat-map follow-up; catalogue vocabulary unchanged).

## The catalogue (22 defined; 21 active; C-11 DEFERRED until M3 per R-11)

| Id | Capability | L1 domain | Status |
|---|---|---|---|
| C-01 | Portfolio and programme management | programme_benefits | active |
| C-02 | Enterprise architecture design (ADM) | strategy_architecture | active |
| C-03 | Project delivery | delivery_operations | active |
| C-04 | Work-package completion | delivery_operations | active |
| C-05 | Decision forums | organisation_governance | active |
| C-06 | Accountability assignment (RACI) | organisation_governance | active |
| C-07 | Measurement and improvement | measurement_data | active |
| C-08 | Tool governance | platform_tools | active |
| C-09 | Software delivery | delivery_operations | active |
| C-10 | Marketing | market_content | active |
| C-11 | Sales | market_content | DEFERRED until M3 (R-11) |
| C-12 | Content production | market_content | active |
| C-13 | Content analysis | market_content | active |
| C-14 | Website review and redesign | market_content | active |
| C-15 | Web presence | market_content | active |
| C-16 | Knowledge and memory | measurement_data | active |
| C-17 | Agent integration | platform_tools | active |
| C-18 | Strategy and motivation modelling | strategy_architecture | active |
| C-19 | Architecture governance and compliance | strategy_architecture | active |
| C-20 | Capability-based planning | strategy_architecture | active |
| C-21 | Benefits realisation management | programme_benefits | active |
| C-22 | Data architecture and ownership | measurement_data | active |

- Counts: **22 defined**, **21 active** (`C-01…C-10`, `C-12…C-22`), **C-11 DEFERRED until M3
  opens per R-11** (not seeded active; excluded from the 21 active rows and planning reads).
- 7 L1 default domains (tenant-editable defaults): `strategy_architecture`, `programme_benefits`,
  `organisation_governance`, `delivery_operations`, `market_content`, `measurement_data`,
  `platform_tools`.
- One definition (`capability`), two usages: business catalogue (domain/portfolio/owner) and run
  capability (`capability_agent`, readiness).

## Acceptance

- The full catalogue C-01…C-22 is recorded with the 21 active ids (`C-01…C-10`, `C-12…C-22`) and
  `C-11` explicitly DEFERRED until M3 per R-11.
- The 7 L1 default domains and the one-definition/two-usages rule are adopted with adoption date
  2026-12-19 (R-04).
- No `C-11` active row or planning read exists until M3 opens.
- The catalogue definition agrees with `02-capability-catalogue-decision.md` §3a/§3d and
  `TRACEABILITY.md` (b).

## Status and approval

- **opened on GitHub 2026-12-21 as conveyor#3298** — this body is the prepared body, opened with owner approval.
- The owner approves and opens the issue; the adoption record is not fabricated here.
