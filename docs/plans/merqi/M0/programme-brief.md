---
document: merqi/M0-programme-brief
version: 1
status: draft
project: M0
category: programme-brief
owner: programme-manager
reviewer: SRO
review_date: 2027-01-15
---

# Programme brief — merqi consolidation increment

## 1. Vision

A tenant's marketing and sales work runs inside conveyor: targets are found, enriched and engaged
by governed runs; leads become cards; demos, proposals and contracts are produced from templates
and approvals; paid media renders are metered; and every action, decision and artefact is the same
conveyor record the rest of the programme uses. The capability is visible in the operator app and
in the Gemba Walk's Marketing and Sales rooms, and nothing is invented by a client.

## 2. Benefit candidates (baselines unmeasured)

| Candidate | Why it matters | Baseline | Target | Measure |
|---|---|---|---|---|
| Lead response time | revenue depends on speed to first meaningful contact | unmeasured — M1 | fixed after M1 | time from inbound lead to first recorded outreach |
| Campaign-to-lead conversion | shows whether pull-based marketing produces pipeline | unmeasured — M1 | fixed after M1 | qualified leads per campaign / spend |
| Manual touches per closed deal | agentic sales should remove handoffs, not add them | unmeasured — M1 | fixed after M1 | recorded manual interventions per deal |
| Cost per rendered asset | production is paid; duplication is expensive | unmeasured — M1 | fixed after M1 | metered cost per published asset |
| Duplicated surfaces retired | the owner's distrust is about duplication and drift | unmeasured — M1 | fixed after M1 | count of surfaces serving the same capability across the old applications |
| Incident rate on marketing/sales flows | reliability of the capability | unmeasured — M1 | fixed after M1 | failed runs and silent-failure reports per week |

No benefit profile is created until M1 measures the baseline while the old applications still run.
An unmeasured baseline is reported `unmeasured`, never zero.

## 3. Cost, timescale and effort

Unmeasured. M1 inventories the surfaces and M2 estimates the delivery; the programme brief is
re-baselined at the tranche-14 review with those measurements. The known cost classes are: the
production-layer gap (`produce.still`, `produce.render`, `produce.qc`), the marketing and sales
domain actions, the growth refactor, the CRM dependency, data migration and the decommission.

## 4. Risks

| Risk | Impact | Response |
|---|---|---|
| The current applications' behaviour is not trustworthy | a ported feature may be a hallucinated or broken one | M1 classifies every surface keep/refactor/drop/reuse with evidence; drops are signed |
| Hidden coupling to the CRM | the capability cannot leave Twenty cheaply | M2 maps the dependency; M6 prices fork depth and decides |
| Production toolset gap | marketing/sales flows cannot publish assets | M5 delivers `produce.still/render/qc` against the existing blueprint manifest |
| Licensing and metering drift | paid renders without a gate | M2 designs the gates; M3/M4 accept only metered paths |
| Scope spread across four old applications | delivery stalls | the dossier's tranches and the tranche reviews decide continue/pause/stop |
| Gemba Walk spec is Proposed | rooms/routes may move | M2 designs the destinations and the owner approves the placement |

## 5. Delivery options

1. **Do nothing.** The old applications keep running: duplicated surfaces, silent cross-application
   failures and unreviewed code continue; the w2v services keep their own control plane. Rejected
   by the owner's direction.
2. **Lift and shift.** Rewrite the existing behaviour as-is. Rejected: the existing behaviour is
   the thing being distrusted, and "fully refactored" is the owner's instruction.
3. **Objective-first rebuild in conveyor (chosen).** Define the capability from the objective,
   audit the old applications for capabilities worth carrying, build them as conveyor actions and
   procedures, keep only the dependencies that earn their place, and retire the rest.
4. **Buy a marketing suite.** Not considered: the differentiator is the conveyor operating model
   and the w2v production toolset already absorbed.

## 6. Candidate projects and timing

| Tranche | Projects | When |
|---|---|---|
| 14 | M0 definition; M1 as-is audit; M2 architecture and dependency decisions | now, after this registration |
| 15 | M3 sales; M4 marketing; M5 production toolset; M6 growth and CRM | after the tranche-14 review |
| 16 | M7 cutover and decommission | after the tranche-15 review |

Each project registers in the seed when its first unit is opened (the design-pack gate refuses a
non-built project with no open unit). The briefs are in `M0/briefs/`.

## 7. Current operations (measured summary)

- The sales application is a Python/FastAPI service with its own PostgreSQL database and a small
  route surface; no frontend.
- The marketing application is a Python/FastAPI service with PostgreSQL + pgvector, Redis, Celery
  workers, a SvelteKit frontend and SDKs; it uses the CRM as its system of record.
- The growth application is a TypeScript Twenty app (objects, views, logic functions) with no own
  database; it is a BFF over an autonomy control service.
- The CRM is an open-source Twenty fork carried on a private branch with an SSO image overlay; its
  admin provisioning is a known operational requirement.
- The w2v Studio stack turns tenant briefs into media through blueprint DAGs; merqi already calls
  its brand/analysis and media capabilities, and its licensing is per-tenant.
