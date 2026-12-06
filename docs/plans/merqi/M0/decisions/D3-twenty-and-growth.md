---
document: merqi/M0-decisions/D3-twenty-and-growth
version: 1
status: draft
project: M0
category: decision
owner: solution-architect
reviewer: SRO
review_date: 2027-01-15
---

# D3 — Twenty and growth: what they offer, and the native-conveyor alternative

## Context

Twenty reuse is the working assumption for the merqi increment (owner direction 2026-12-04), growth
is to be refactored in place, and a smaller or no-CRM option stays open with its measured cost
(`M0/briefs/M6-growth-and-twenty.md`). The owner does not yet know what growth and Twenty actually
offer, has said a simple CRM can be added to the conveyor database with native Rust tools, and
defers the depth decision to M6. This record states the facts the decision needs; it does **not**
decide.

## Decision

**Deferred to M6 (owner, 2026-12-04).** Twenty reuse remains a working assumption, not a commitment.
M1 inventories the CRM facts and growth surfaces actually used; M2 prices the options against the
architecture contract; the M6 inception decides reuse, fork depth or replacement, records the reason
and the maintenance cost, and names who approved it (M6.1). M2/M3/M4 must keep CRM facts behind an
interface so the decision can still go either way.

**Amended in part by D4 (2026-12-04).** Twenty and growth now default to **no**; the four
repositories are read-only inputs and conveyor takes no runtime dependency. M6 reopens only on a
measured M1 case, and M6 is re-scoped to native CRM cards plus any confirmed autonomy-governance
gap. The factual description below stands as the record of what Twenty and growth offer.

## Consequences

- **Superseded in part by D4:** the no-Twenty option is now the default, so the growth-host
  relocation and the fork maintenance below are not carried unless M1 measures a reopen case.
- No merqi design hardwires Twenty's GraphQL schema or workspace model; the lead/handover model is
  expressed in conveyor terms and bound to whichever CRM survives the decision.
- **Growth's host depends on the decision.** Growth is a Twenty app: its front components and
  `/s/growth/*` logic functions run inside a Twenty workspace. "Refactor growth in place" is only
  possible while Twenty remains; the no-Twenty option must also price moving the governance surface
  into conveyor (`apps/web`, the walk) or retiring it. M6 prices that relocation explicitly.
- The private fork's SSO overlay, branch patches and workspace provisioning are maintenance carried
  only if reuse is chosen; M6 measures them.

## Evidence

**What Twenty offers.** The repository `twenty/` is an open-source CRM monorepo. Its README states
the product gives "the building blocks of a modern CRM (objects, views, workflows, and agents)" and
lets a team extend them as code. Apps are defined as code (`defineObject`, fields, views) and
published to a workspace (`twenty app:publish --private`). The stack is React (frontend), NestJS
(backend), PostgreSQL, Redis and GraphQL; it self-hosts with Docker Compose. The monorepo ships the
app UI (`packages/twenty-front`), the server (`packages/twenty-server`), shared UI, emails, a CLI,
an app SDK, a client SDK and a Zapier integration. Workspaces, metadata/object definitions, roles
and instance/workspace migrations are first-class (`twenty/CLAUDE.md`). Sources: `twenty/README.md`,
`twenty/CLAUDE.md`, `twenty/packages/`.

**What the private fork adds.** The programme's checkout is a Twenty fork on a private branch with
an SSO image overlay; its exact behaviour is `unverified` until M1. A provisioned tenant admin must
be admin from first login (M6.4), so workspace provisioning is a known operational cost.

**What growth offers.** `growth/` is a standalone **private Twenty app** built over the published
Twenty SDKs — *not* a fork of the monorepo — and a BFF over the Autonomy Control Service
(`growth/README.md`). It renders the autonomy-governance surface inside Twenty: effective autonomy,
the tenant-editable capability matrix, policy history, and the approval queue and lifecycle (the
five Waves). Its 20+ `/s/growth/*` logic functions under `logic-functions/{control,sales}/` are the
only browser-to-control-plane path, covering policy, approvals, overrides, commands, audit, the four
Level-3 sales capabilities and CRM reads/writes (opportunities, tasks, timeline). It also carries
edge caller identity, per-tenant licence tokens and contract bearer-stripping. Sources:
`growth/README.md`, `growth/CLAUDE.md`, `growth/src/`.

**The native conveyor CRM option.** A simple CRM can live in conveyor's own database and actions:
the CRM facts the sales and marketing flows actually use — growth today reads and writes
opportunities, tasks and a timeline — as conveyor aggregates, Rust actions in the registry, RLS per
tenant, with approvals, documents, search and boards reused. It removes the Twenty fork, SSO
overlay, workspace provisioning and upstream merge; it costs the build and the data migration, and
it removes growth's Twenty host (see Consequences). Which facts are actually used is unmeasured for
merqi until M1.

## Alternatives

- **Upstream Twenty + thin overlay** — least fork maintenance; provisioning and SSO still carried.
- **Keep and deepen the fork** — more control; deliberate patch carriage and merge cost.
- **Native conveyor CRM** — fewest dependencies; highest build/migration cost and a growth-host move.
- **Defer to M6 with measured cost** — chosen: M1 facts + M2 pricing + M6 decision with an approver.

## Links

- `docs/plans/merqi/M0/briefs/M1-as-is-analysis.md` (the facts used)
- `docs/plans/merqi/M0/briefs/M2-target-architecture.md` (option pricing)
- `docs/plans/merqi/M0/briefs/M6-growth-and-twenty.md` (the decision)
- `docs/plans/merqi/M0/reuse-and-dependency-map.md` §3
- `docs/plans/merqi/M0/decisions/DECISION-REGISTER.md`
