# Role map

The roles conveyor defines, and the line that defines each one. This is a **lens, not a series**: an
article is written for an audience and a question, and afterwards is judged more or less relevant to a
set of roles. Nothing here is a target list — no role is required to have an article, and an article
claiming more than three `primary` roles is claiming it helps everyone, which means it helps no one.

Ids are prefixed by group so they stay unique (`member` is both a principal and a board role, and a
forum seat). An article's manifest carries `roles: principal-admin:primary, job-product-owner:secondary`.

## Provenance

Taken from the conveyor repository on **2026-12-06**. If conveyor's specification has moved since, this
table must be re-derived before the role labels are trusted — a stale role map silently mislabels
articles. Source column is `path:line` in the conveyor repo.

## Principals — who can act in the system

| id | role | source | note |
|---|---|---|---|
| `principal-admin` | admin | `crates/auth/src/principal.rs:18` | full administration of a tenant |
| `principal-member` | member | `crates/auth/src/principal.rs:18` | acts within assigned work |
| `principal-viewer` | viewer | `crates/auth/src/principal.rs:18` | reads, decides nothing |
| `principal-kata-executor` | kata-executor | `crates/auth/src/principal.rs:18` | runs kata rounds; the improvement lane |

## Board — who is shown as responsible at board level

| id | role | source | note |
|---|---|---|---|
| `board-owner` | owner | `migrations/0004_board.sql:27` | display role; `owner` was retired from RBAC in `0028_rbac_provisioning.sql:117` |
| `board-admin` | admin | `migrations/0004_board.sql:27` | display only, distinct from `principal-admin` |
| `board-member` | member | `migrations/0004_board.sql:27` | display only |
| `board-viewer` | viewer | `migrations/0004_board.sql:27` | display only |

## Approver kinds — who (or what) may decide a gate

| id | role | source | note |
|---|---|---|---|
| `gate-human` | human | `crates/domain/src/development.rs:39` | the default; `human_only` gates can never be reassigned |
| `gate-auto` | auto | `crates/domain/src/development.rs:39` | earned autonomy, granted on record |
| `gate-triage-agent` | triage-agent | `crates/domain/src/development.rs:39` | routes and classifies, decides narrowly |
| `gate-rule` | rule | `crates/domain/src/development.rs:39` | a stated condition, not a judgement |
| `gate-agent` | agent | `crates/domain/src/development.rs:39` | an assigned agent acting within its brief |
| `gate-service` | service | `crates/domain/src/development.rs:39` | a system actor (CI, scanner, scheduler) |

Note: the requester of a gate can never decide it (`crates/domain/src/approval.rs:241`). That is a
property of the role, not a configurable policy, and it is one of the load-bearing transfers in RQ-2.

## Forum seats — decision forums

| id | role | source | note |
|---|---|---|---|
| `seat-chair` | chair | `docs/SPEC_V2.md:883` | runs the forum and rules on procedure |
| `seat-member` | member | `docs/SPEC_V2.md:883` | decides |
| `seat-presenter` | presenter | `docs/SPEC_V2.md:883` | brings the case, cannot decide their own |
| `seat-observer` | observer | `docs/SPEC_V2.md:883` | may see, may not decide |
| `seat-delegate` | delegate | `docs/SPEC_V2.md:883` | acts for an absent decider, within limits |

## RACI — how authority is expressed

| id | role | source | note |
|---|---|---|---|
| `raci-responsible` | responsible | `docs/SPEC_V2.md:372` | does the work |
| `raci-accountable` | accountable | `docs/SPEC_V2.md:372` | owns the outcome; exactly one per work package |
| `raci-consulted` | consulted | `docs/SPEC_V2.md:372` | asked before the decision |
| `raci-informed` | informed | `docs/SPEC_V2.md:372` | told after it |

## Department jobs

| id | role | source |
|---|---|---|
| `job-product-owner` | product owner | `docs/SPEC_V2.md:319` |
| `job-architect` | architect | `docs/SPEC_V2.md:319` |
| `job-tech-lead` | tech lead | `docs/SPEC_V2.md:319` |
| `job-backend-engineer` | backend engineer | `docs/SPEC_V2.md:319` |
| `job-frontend-engineer` | frontend engineer | `docs/SPEC_V2.md:319` |
| `job-data-engineer` | data engineer | `docs/SPEC_V2.md:319` |
| `job-platform-engineer` | platform engineer | `docs/SPEC_V2.md:319` |
| `job-reviewer` | reviewer | `docs/SPEC_V2.md:319` |
| `job-release-manager` | release manager | `docs/SPEC_V2.md:319` |
| `job-technical-writer` | technical writer | `docs/SPEC_V2.md:319` |
| `job-qa-engineer` | QA engineer | `docs/SPEC_V2.md:319` |
| `job-security-reviewer` | security reviewer | `docs/SPEC_V2.md:319` |
| `job-performance-engineer` | performance engineer | `docs/SPEC_V2.md:319` |
| `job-incident-commander` | incident commander | `docs/SPEC_V2.md:319` |
| `job-sre` | SRE / on-call | `docs/SPEC_V2.md:319` |
| `job-platform-operator` | platform operator | `docs/SPEC_V2.md:319` |
| `job-pm` | PM | `docs/SPEC_V2.md:319` |
| `job-programme-manager` | programme manager | `docs/SPEC_V2.md:319` |
| `job-portfolio-analyst` | portfolio analyst | `docs/SPEC_V2.md:319` |
| `job-kanban-coach` | kanban coach | `docs/SPEC_V2.md:319` |
| `job-kata-facilitator` | kata facilitator | `docs/SPEC_V2.md:319` |
| `job-measurement-engineer` | measurement engineer | `docs/SPEC_V2.md:319` |

## Programme governance — the MSP-shaped layer

| id | role | source | note |
|---|---|---|---|
| `gov-sponsoring-group` | sponsoring group | `docs/SPEC_V2.md:1276` | owns the benefit case |
| `gov-sro` | senior responsible owner | `docs/SPEC_V2.md:1276` | accountable to the group for the programme |
| `gov-programme-board` | programme board | `docs/SPEC_V2.md:1276` | decides at tranche boundaries |
| `gov-programme-office` | programme office | `docs/SPEC_V2.md:1276` | keeps the truth: plan, risks, dependencies |
| `gov-programme-architect` | programme architect | `docs/SPEC_V2.md:1276` | coherence across projects |
| `gov-bcm` | business change manager | `docs/SPEC_V2.md:1276` | lands the change in the operation |
| `gov-pmo-lead` | PMO lead | `docs/SPEC_V2.md:1276` | runs the office |
| `gov-quality-manager` | quality manager | `docs/SPEC_V2.md:1276` | owns the quality bar and its evidence |

Seeded values: `seed/programme-definition.json:7` (`sro`, `bcm`, `sponsoring_group`, `board`),
`seed/organisation.json:147`.

## How a role label is assigned

1. Write the article for an audience and a question. Do not start from a role.
2. After the draft, ask of each candidate role: *would this role decide differently after reading it?*
   Yes → `primary`. They need it to understand someone else's decision → `secondary`. Background only →
   `context`.
3. Cap `primary` at three. If more than three qualify, the article is too broad — split it or narrow
   the claim.
4. Roles are revisable. When a later article reveals an earlier labelling was wrong, fix the manifest;
   the labels are data, not history.
