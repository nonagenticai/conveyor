---
document: claude-code-setup-2026-12-27
title: Claude Code setup — status report 2026-12-27
version: 1
status: current
category: programme-governance
programme: conveyor buildout
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
related_project: P0, T0, CODING-DRILL
rationale: the dated inventory of the Claude Code setup on the developer host — what exists, what works (live probes), what is missing to be finished, what the conveyor programme gains and the ordered remaining steps; the status half of the owner direction of 2026-12-27.
---

# Claude Code setup — status report 2026-12-27

Measured on the developer host (m4.local, Claude Code 2.1.358) on **2026-12-27**. Companion to the
owner direction `docs/plans/owner-direction-2026-12-27-claude-code-setup.md`. Tokens are named,
never printed; counts are the measured values at this date.

**State: PARTIAL — installed and live, one defect open.** Both MCP surfaces answer with the
session bearer and the right tool counts, the user-scope server entries are gone and the tokens
are in the session environment. The role agents do not yet receive their MCP tools: the installed
agent frontmatter carries the `mcpServers:` YAML mapping that Claude Code 2.1.358 silently
ignores; the fix is fleet PR #149 (open) and the next host sync.

## 1. What exists

| Piece | State | Evidence |
|---|---|---|
| Fleet install (skills, agents, hooks, scripts) | INSTALLED | `~/.claude/.claude-fleet-manifest`, installed revision `5660fd34` (the fleet main after PR #148 merged 2026-12-27 08:09Z); `~/.claude/state/fleet-drift.json` = `clean`; `~/.claude/state/claude-fleet-sync.installed` = `5660fd34` |
| `coding-mcp` skill | INSTALLED | `~/.claude/skills/coding-mcp/SKILL.md` (26,682 bytes, 10:15) — role-scoped session entry, 359-tool surface, SEP-2663 tasks, `coding mcp-hook`, exit codes |
| `conveyor-mcp` skill | INSTALLED | `~/.claude/skills/conveyor-mcp/SKILL.md` (10,438 bytes) — endpoint, licence-bearer auth, mcp channel grant, tool naming, `_version`, tasks, edge cap |
| Ways-of-working skills | INSTALLED | `~/.claude/skills/`: `conveyor-api`, `conveyor-program`, `conveyor-contributor`, `conveyor-reviewer`, `conveyor-sop`, `conveyor-gate-approval`, `bdd-delivery`; 91 `coding-*` skills |
| Role agents | INSTALLED (frontmatter defect) | `~/.claude/agents/coding-mcp.md`, `~/.claude/agents/conveyor-mcp.md` + 18 `coding-*`, `browser-tester`, 5 pentest agents — 25 role-scoped; the installed `mcpServers:` block is the YAML mapping (ignored by 2.1.358) |
| Policy hook on the coding MCP path | WIRED | `~/.claude/hooks/coding-policy-guard.py` on matcher `mcp__coding__.*` — claim-before-branch, one PR per unit, protected rule paths, DCO sign-off; single-use audited overrides `FLEET_CODING_{CLAIM,SECOND_PR,PROTECTED,DCO}_OVERRIDE` |
| Opt-in no-bash guard | WIRED, INACTIVE | `~/.claude/hooks/coding-tool-guard.py` on matcher `.*`; active only with `CODING_TOOL_GUARD=1` or `~/.claude/state/coding-tool-guard.json` (absent) |
| Advisory nudge | WIRED | `~/.claude/hooks/coding-api-nudge.py` on Bash — a hint for raw curl to the coding API, never denies |
| Override reader | INSTALLED | `~/.claude/hooks/_mcp_override.py` — single-use sentinel, 15 min TTL, audit line before allow |
| Session tokens | PRESENT | `~/.claude/settings.json` `env.CODING_TOKEN`, `env.CONVEYOR_TOKEN`, `env.KALI_TOKEN` (43-char licence bearers; never printed) |
| Permission allow-list | PRESENT | `~/.claude/settings.json` `permissions.allow` names `mcp__coding__*` and `mcp__conveyor__*` |
| User-scope MCP servers | REMOVED | `~/.claude.json` global `mcpServers` = `{}`; migration backup `~/.claude/settings.json.bak-mcp-role-20261227T091602Z`; `mcp-role-migrate.py --check` = clean |
| Repo MCP configs | EMPTY | `~/Movies/nonagenticai/.mcp.json` = `{"mcpServers": {}}`; no `.mcp.json` in conveyor or coding |
| Role registry and scripts | PRESENT | fleet `mcp-roles.json` (6 server definitions, `${VAR}` placeholders only), `scripts/mcp-role-scope.py --check` (63 agents, 25 role-scoped, exit 0), `scripts/mcp-role-migrate.py --check` (clean) |

## 2. What works (live probes, 2026-12-27)

| Probe | Result |
|---|---|
| conveyor `https://conveyor.nonagentic.ai/mcp` `initialize` | 200 — rmcp 3.17.0, protocol 2025-11-25, `io.modelcontextprotocol/tasks` extension advertised |
| conveyor `tools/list` | 1,462 tools (4.59 MB response) — the tenant mcp channel grant (owner decision 2026-12-26: every grantable action) |
| conveyor `tools/call` `tranches_list` | 200, `duration_ms` + `output` returned |
| coding `https://api.nonagentic.ai/coding/mcp` `initialize` | 200 — protocol 2026-07-28, tasks extension advertised |
| coding `tools/list` | 359 tools (52 fixed + 307 generated) |
| coding `tools/call` `github_call` `repos_get` `nonagenticai/conveyor` | 200 — GitHub tenancy answers (the earlier 403 `github_app_not_installed` regression is gone) |
| coding deployment | `CODING_MCP_HTTP=1`, `CODING_MCP_TASKS=1`, `CODING_DEFAULT_TENANT=conveyor` |
| fleet tests | `test-conveyor-mcp.sh` 15/0 · `test-coding-hooks.sh` 37/0 · `test-coding-policy-guard.sh` 34/0 · `test-mcp-role-scope.sh` 23/0 |

## 3. What is missing to be "finished"

1. **The role agents do not receive their MCP tools yet.** The installed `coding-mcp` and
   `conveyor-mcp` agents carry `mcpServers:` as a YAML mapping; Claude Code 2.1.358 reads the
   field as a YAML **list** of one-key maps and ignores a mapping silently — the agents start with
   only `Read`/`Skill`. Fleet PR #149 (`fix(mcp-role-scope): emit mcpServers as the YAML list
   Claude Code reads`, open) emits the list form and regenerates all 25 agents; the fix reaches
   the host on the next hourly fleet sync after the merge. A server also connects asynchronously
   (conveyor `tools/list` is ~4.6 MB, ~3.4 s), so a probe must wait a few seconds before its
   first prompt.
2. **The programme placement is recorded but not yet applied to the A3 plan.** The owner direction
   and the proposed `CLAUDE-SETUP` project (C-09, tranche 0, WBS skeleton, scenarios) are in the
   owner-direction note. The plan files (`a3-remediation-plan.json`, `a2-trace-matrix.json`,
   `capability-model.md`) are owned right now by the open owner-decisions lane #4157 (PR #4163),
   which is re-baselining them; the placement is applied by the next A3/A4 re-baseline.
3. **The no-bash guard is off by default (by design).** `coding-tool-guard.py` activates per
   session with `CODING_TOOL_GUARD=1` or `~/.claude/state/coding-tool-guard.json`; a general
   session keeps Bash/Write/Edit. A coding-only no-bash session must opt in.
4. **`mcp-role-scope.py --check` runs from the fleet repo, not from `~/.claude`.** The script
   reads `mcp-roles.json` next to the repo root; `~/.claude/mcp-roles.json` is not installed, so
   the installed copy exits 2 ("cannot read …/mcp-roles.json"). The check is a repo check.

## 4. What the conveyor programme gains

- Every Claude Code session can call **conveyor's own action surface** (1,462 tools on the tenant
  mcp channel grant) and **the coding app's tools** (359 tools) directly over MCP — the
  programme's tools are used by, and tested by, the sessions that build the programme.
- The **conveyor way of working is enforced on the MCP path**: `coding-policy-guard.py` mirrors
  the local hooks (claim before branch, one PR per unit, protected rule paths, DCO sign-off) and
  audits every override.
- **Role-scoped disclosure**: a general session carries 0 MCP tools (the six user-scope servers
  put 1,908 tools, ~1.26M tokens of schema, into every session before 2026-12-27); a session
  that needs a surface runs the role agent that names it.
- Sessions stop rebuilding conveyor's and coding's functions in shell/Python and call the durable
  surfaces instead.

## 5. Ordered remaining steps

| # | Step | Acceptance |
|---|---|---|
| 1 | Merge fleet PR #149 (list-form `mcpServers:` frontmatter), then let the hourly fleet sync install the merged main (or run `claude-fleet-sync.sh --repo <fleet checkout>`); confirm `~/.claude/state/claude-fleet-sync.installed` moved and `~/.claude/agents/conveyor-mcp.md` carries the list form | a `claude --agent conveyor-mcp` probe with a delayed first prompt lists `mcp__conveyor__*` tools (~1,462); a `claude --agent coding-mcp` probe lists `mcp__coding__*` (359); a general session in `/tmp` lists 0 `mcp__` tools |
| 2 | Apply the `CLAUDE-SETUP` placement in the next A3/A4 re-baseline once #4157 (PR #4163) lands: project row (C-09, tranche 0), requirement RQ-17, WBS skeleton, scenario inventory entries, pinned counts in the two checkers | `python3 -I scripts/check-remediation-plan.py --check` and `python3 -I scripts/check-architecture-trace.py --check` exit 0 with `CLAUDE-SETUP` traced in tranche 0 under C-09 |
| 3 | Decide the no-bash guard policy for coding-only sessions: opt in with `CODING_TOOL_GUARD=1` or `~/.claude/state/coding-tool-guard.json`; keep it inactive for general sessions | a coding-only session refuses Bash/Write/Edit with the guard active; a general session is unaffected |
| 4 | Make the installed `mcp-role-scope.py --check` usable from `~/.claude` (install `mcp-roles.json` beside it, or document the fleet-repo invocation in the skill) | `python3 ~/.claude/scripts/mcp-role-scope.py --check` exits 0 (63 agents, 25 role-scoped) |
| 5 | Record the live probe evidence (tool counts, agent probe, guard test) as the `CLAUDE-SETUP` project's evidence once the project row exists | the project's evidence cites the probe date, the two counts and the agent probe result |
