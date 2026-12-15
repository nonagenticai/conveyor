---
document: merqi/M6-disposition-register
version: 1
status: draft
project: M6
category: architecture-analysis
owner: business-analyst
reviewer: SRO
review_date: 2027-01-15
---

# M6 — Twenty and growth disposition register

One disposition per Twenty and growth surface named by `docs/plans/merqi/M0/decisions/D3-twenty-and-growth.md`
and `docs/plans/merqi/M0/autonomy-governance-coverage.md`. The vocabulary is fixed to **reuse**
(already carried by conveyor without a port), **rewrite** (rebuilt in conveyor on its own
primitives) and **drop** (not carried into conveyor). D4 keeps the four repositories read-only
inputs and defaults Twenty and growth to no; a `drop` means not carried into conveyor, not that the
running old application is changed or decommissioned.

The source column records `unverified` for every surface: D3 and the coverage note name them, and
the coverage note measured conveyor's own primitives, but M1 did not measure the Twenty or growth
source repositories (`docs/plans/merqi/M1/capability-inventory.md` §6). Each row stays named rather
than silently removed. No session signs the register; every `signature` is `pending` until the
owner signs.

## 1. Inventory (19 surfaces)

| ID | Surface | Source |
|---|---|---|
| M6-S01 | Twenty CRM objects, fields and views | unverified |
| M6-S02 | Twenty workflows and agents | unverified |
| M6-S03 | Twenty GraphQL and NestJS server stack | unverified |
| M6-S04 | Twenty PostgreSQL and Redis persistence | unverified |
| M6-S05 | Twenty frontend packages (`twenty-front`, shared UI, emails, CLI, SDKs, Zapier) | unverified |
| M6-S06 | Twenty workspace provisioning, roles and workspace/instance migrations | unverified |
| M6-S07 | Twenty private fork SSO overlay and branch patch carriage | unverified |
| M6-S08 | Growth effective autonomy | unverified |
| M6-S09 | Growth tenant-editable capability matrix | unverified |
| M6-S10 | Growth policy history | unverified |
| M6-S11 | Growth approval queue and lifecycle (five Waves) | unverified |
| M6-S12 | Growth RACI per area of work | unverified |
| M6-S13 | Growth RACI per agent | unverified |
| M6-S14 | Growth control logic functions (`/s/growth/*`: policy, approvals, overrides, commands, audit) | unverified |
| M6-S15 | Growth sales CRM read/write functions (opportunities, tasks, timeline) | unverified |
| M6-S16 | Growth BFF over the Autonomy Control Service | unverified |
| M6-S17 | Growth Autonomy Control Service | unverified |
| M6-S18 | Growth edge caller identity, per-tenant licence tokens and contract bearer-stripping | unverified |
| M6-S19 | Growth front components and the Twenty host | unverified |

## 2. Disposition (19 rows)

| ID | Surface | Disposition | Basis | Signature |
|---|---|---|---|---|
| M6-S01 | Twenty CRM objects, fields and views | drop | D4 fresh build: no Twenty runtime; CRM facts are native typed cards (D5, M3/M4) | pending |
| M6-S02 | Twenty workflows and agents | drop | D4 fresh build: no Twenty runtime; conveyor runs, procedures and card workflows carry workflow | pending |
| M6-S03 | Twenty GraphQL and NestJS server stack | drop | D4 fresh build: conveyor serves Rust actions and takes no GraphQL or NestJS runtime | pending |
| M6-S04 | Twenty PostgreSQL and Redis persistence | drop | D4 fresh build: no Twenty datastore; conveyor uses its own PostgreSQL store | pending |
| M6-S05 | Twenty frontend packages (`twenty-front`, shared UI, emails, CLI, SDKs, Zapier) | drop | D4 fresh build: conveyor apps/web and the walk carry the client surfaces; no Twenty frontend package is carried | pending |
| M6-S06 | Twenty workspace provisioning, roles and workspace/instance migrations | drop | D4 fresh build: no Twenty workspace model; conveyor tenancy and row-level security carry the boundary | pending |
| M6-S07 | Twenty private fork SSO overlay and branch patch carriage | drop | D4 fresh build: the fork, SSO overlay and patch carriage are maintenance not carried (D3, D4) | pending |
| M6-S08 | Growth effective autonomy | rewrite | Coverage note G4: no autonomy concept in conveyor; derive on authority.resolve, job_authorities.get and capability_agents.get | pending |
| M6-S09 | Growth tenant-editable capability matrix | rewrite | Coverage note G2: map the matrix semantics onto job_authorities, authority and capability_agents; no new table unless M1 proves the use | pending |
| M6-S10 | Growth policy history | rewrite | Coverage note G3: policy history derives from audit.list, events.list and ladder.list; add a version read only if M1 proves the need | pending |
| M6-S11 | Growth approval queue and lifecycle (five Waves) | reuse | Coverage note: approvals.*, approval policies, lifecycle states, expiry and dual control already carry the queue | pending |
| M6-S12 | Growth RACI per area of work | reuse | Coverage note: raci.assign, raci.revoke, raci.list and raci.matrix cover RACI per area of work | pending |
| M6-S13 | Growth RACI per agent | rewrite | Coverage note G1: RACI per agent is partial through seats; add an agent linkage only if M1 measures a used growth fact | pending |
| M6-S14 | Growth control logic functions (`/s/growth/*`: policy, approvals, overrides, commands, audit) | rewrite | Each control function maps onto an existing conveyor primitive (approvals, authority, raci, audit) in native Rust actions | pending |
| M6-S15 | Growth sales CRM read/write functions (opportunities, tasks, timeline) | rewrite | CRM facts rebuild as native typed cards and Rust actions (D5, M3/M4); no Twenty app function is carried | pending |
| M6-S16 | Growth BFF over the Autonomy Control Service | drop | D4 fresh build: conveyor's API is the one surface; no growth BFF is carried | pending |
| M6-S17 | Growth Autonomy Control Service | rewrite | The governance primitives live in conveyor actions (approvals.*, authority.*, raci.*, job_authorities.*); no external service is carried | pending |
| M6-S18 | Growth edge caller identity, per-tenant licence tokens and contract bearer-stripping | rewrite | Conveyor authenticates Keycloak principals and per-tenant licences at the action boundary; bearer-stripping is not carried | pending |
| M6-S19 | Growth front components and the Twenty host | drop | D4 fresh build: no Twenty host; any needed view is built in conveyor's web app | pending |

## 3. Summary

| Disposition | Rows |
|---|---|
| reuse | 2 |
| rewrite | 8 |
| drop | 9 |
| **total** | **19** |

The two `reuse` rows ride the existing conveyor approval and RACI primitives. The eight `rewrite`
rows rebuild the governance surfaces as native conveyor actions and typed cards, with no Twenty or
growth runtime. The nine `drop` rows are the Twenty platform, its fork and host surfaces and the
growth BFF. Every signature is `pending`; the owner signs the register.

## Links

- `docs/plans/merqi/M0/decisions/D3-twenty-and-growth.md`
- `docs/plans/merqi/M0/decisions/D4-fresh-build-posture.md`
- `docs/plans/merqi/M0/autonomy-governance-coverage.md`
- `docs/plans/merqi/M0/briefs/M6-growth-and-twenty.md`
- `docs/plans/merqi/M1/capability-inventory.md` §6
- `docs/plans/merqi/M1/disposition-register.md`
