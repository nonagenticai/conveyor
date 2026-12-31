---
document: owner-direction-2026-12-27-claude-code-setup
title: Owner direction — 2026-12-27 — finish the Claude Code setup early and place it in the programme
version: 1
status: recorded
category: programme-governance
programme: conveyor buildout
owner: owner
reviewer: Board
review_date: 2027-01-15
related_project: P0, T0, CODING-DRILL
rationale: the owner direction of 2026-12-27 that the Claude Code setup is finished early so sessions work through the conveyor and coding tools and follow the conveyor way of working; records the direction, the proposed programme placement and the sequencing behind the open owner-decisions lane #4157.
---

# Owner direction — 2026-12-27 — finish the Claude Code setup early

**Recorded:** 2026-12-27 · **Owner:** conveyor programme owner · **Status:** recorded; the A3 plan
application is sequenced behind the open owner-decisions lane #4157 (PR #4163), which owns the
plan files while it re-baselines them.

## 1. The direction (owner, 2026-12-27)

- The Claude Code setup on the developer host is a **first-class, early** item of the programme
  outline — not a side errand.
- It is **finished early** so the conveyor programme can benefit from its own already-available
  tools and **test them**: every session is a live consumer of the conveyor action surface and
  the coding app's tools.
- Sessions use the conveyor and coding tools directly (the conveyor MCP surface and the coding
  MCP surface) and follow the conveyor way of working — claim before branch, one PR per unit,
  DCO sign-off, protected rule paths, the programme model and the delivery contract.

## 2. What the direction covers

The fleet setup that gives a Claude Code session the two tool surfaces:

| Piece | Where |
|---|---|
| Role-scoped MCP servers (never user-global) | the fleet repository's `mcp-roles.json` and each agent's frontmatter `mcpServers:` |
| conveyor MCP surface | `https://conveyor.nonagentic.ai/mcp` — the tenant mcp channel grant (1,462 tools measured 2026-12-27) |
| coding MCP surface | `https://api.nonagentic.ai/coding/mcp` — 359 tools, SEP-2663 tasks (measured 2026-12-27) |
| Tokens | `~/.claude/settings.json` `env.CONVEYOR_TOKEN`, `env.CODING_TOKEN`, `env.KALI_TOKEN` — never in a repository |
| Policy hooks on the MCP path | `~/.claude/hooks/coding-policy-guard.py` — claim-before-branch, one PR per unit, protected rule paths, DCO sign-off |
| Opt-in no-bash guard | `~/.claude/hooks/coding-tool-guard.py` — inactive unless `CODING_TOOL_GUARD=1` or the state marker exists |
| Advisory nudge | `~/.claude/hooks/coding-api-nudge.py` — a hint, never a deny |
| Ways-of-working skills | `conveyor-mcp`, `conveyor-api`, `conveyor-program`, `conveyor-contributor`, `conveyor-reviewer`, `conveyor-sop`, `conveyor-gate-approval`, `coding-mcp`, the `coding-*` suite |
| Status report | `docs/plans/claude-code-setup-2026-12-27.md` |

## 3. Placement in the programme outline

Proposed new project **`CLAUDE-SETUP`** — "Claude Code setup — sessions work through the conveyor
and coding tools". No existing project covers it: `CODING-DRILL` is the coding tool's live ladder
probe (an agent provisions a repo in the coding tool), `T0` is the delivery-item standard and
decision ladder, `A1` is the agent-layer capability record, `T9` is the TOGAF ADM capability.

| Field | Value |
|---|---|
| Key | `CLAUDE-SETUP` |
| Name | Claude Code setup — sessions on the conveyor and coding tools |
| Capability | `C-09` Software delivery (the capability CODING-DRILL delivers) |
| Tranche | `0` — finish early |
| ADM phase / plateau | `g` / `hld` (the delivery-project default; `compliance_review` mandatory) |
| Requirement | a new requirement row (proposed `RQ-17`): "Claude Code sessions use the conveyor and coding MCP tools and the conveyor way of working" |
| Output class | `none` (no declared output) |
| Status | `active` |

Proposed WBS skeleton (ids are allocated when the plan is regenerated):

| Kind | Title | Requirement | Scenarios |
|---|---|---|---|
| phase | CLAUDE-SETUP — Architecture and contract (ADM g, hld) | — | — |
| work_package | CLAUDE-SETUP — architecture contract and scope baseline | RQ-17 | CLAUDE-SETUP.1 |
| phase | CLAUDE-SETUP — Delivery and closure | — | — |
| work_package | CLAUDE-SETUP — Role-scoped MCP servers and tokens | RQ-17 | CLAUDE-SETUP.1, CLAUDE-SETUP.2 |
| work_package | CLAUDE-SETUP — Policy hooks and ways of working on the MCP path | RQ-17 | CLAUDE-SETUP.3 |
| work_package | CLAUDE-SETUP — Live probe: sessions call conveyor and coding tools | RQ-17 | CLAUDE-SETUP.2, CLAUDE-SETUP.3 |
| deliverable | CLAUDE-SETUP — Claude Code setup: declared outputs and accepted evidence | RQ-17 | CLAUDE-SETUP.1, CLAUDE-SETUP.2, CLAUDE-SETUP.3 |

Acceptance scenarios for the project:

```gherkin
Feature: the Claude Code setup is a first-class early programme item

  @verify=CLAUDE-SETUP.1
  Scenario: the owner direction and the placement are recorded
    Given the owner direction of 2026-12-27
    When this note and the status report are read
    Then the direction, the proposed project CLAUDE-SETUP in tranche 0 under C-09 and the sequencing behind #4157 are named

  @verify=CLAUDE-SETUP.2
  Scenario: both MCP surfaces answer a session bearer with the measured tool counts
    Given the host tokens CONVEYOR_TOKEN and CODING_TOKEN in the session environment
    When an MCP initialize and tools/list is sent to the conveyor and coding endpoints
    Then conveyor lists 1,462 tools and coding lists 359 tools, and a read tool call returns data

  @verify=CLAUDE-SETUP.3
  Scenario: the coding MCP path is guarded by the fleet policy hooks
    Given the installed fleet hooks
    When a coding MCP call would break a local policy rule (claim-before-branch, one PR per unit, protected path, DCO)
    Then coding-policy-guard.py refuses it and the only override is a single-use audited sentinel
```

## 4. Why the A3 plan files are not edited in this lane

`docs/plans/architecture/a3-remediation-plan.json`, `docs/plans/architecture/a2-trace-matrix.json`
and `docs/plans/architecture/capability-model.md` are owned by the open owner-decisions lane
**#4157 (PR #4163)**, which is re-baselining the same files (adding projects, capabilities C-23
and C-24, requirements RQ-15 and RQ-16, and updating the pinned counts in
`scripts/check-remediation-plan.py` and `scripts/check-architecture-trace.py`). A parallel edit
would conflict on every one of them and fork the re-baseline.

The placement above is the input the next A3/A4 re-baseline applies: add the project row, the
requirement, the WBS skeleton, the scenario inventory entries and the pinned counts, then run
`python3 -I scripts/check-remediation-plan.py --check` and
`python3 -I scripts/check-architecture-trace.py --check` to green.

## 5. What the programme gains

- Every Claude Code session can call conveyor's own action surface (1,462 tools on the tenant
  mcp channel grant) and the coding app's tools (359 tools) directly — the programme's tools are
  used and tested by the sessions that build the programme.
- The conveyor way of working is enforced on the MCP path by `coding-policy-guard.py`, mirroring
  the local hooks (claim before branch, one PR per unit, protected rule paths, DCO sign-off).
- The setup's remaining work is listed in `docs/plans/claude-code-setup-2026-12-27.md` §5.
