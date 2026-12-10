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
by governed runs; leads become typed cards with linked contact/company cards; demos, proposals and
contracts are produced from templates and approvals; paid media renders are metered; and every
action, decision and artefact is the same conveyor record the rest of the programme uses. The
capability is visible in the operator app and in the walk's existing Portfolio & plan destinations;
no new walk rooms are built (D5), and nothing is invented by a client.

## 2. Benefit candidates (baselines unmeasured)

| Candidate | Why it matters | Baseline | Target | Measure |
|---|---|---|---|---|
| Lead response time | revenue depends on speed to first meaningful contact | unmeasured — M1 | fixed after M1 | time from inbound lead to first recorded outreach |
| Campaign-to-lead conversion | shows whether pull-based marketing produces pipeline | unmeasured — M1 | fixed after M1 | qualified leads per campaign / spend |
| Manual touches per closed deal | agentic sales should remove handoffs, not add them | unmeasured — M1 | fixed after M1 | recorded manual interventions per deal |
| Cost per produced asset | production is paid; duplication is expensive | unmeasured — M1 | fixed after M1 | metered cost per produced asset |
| Incident rate on marketing/sales flows | reliability of the capability | unmeasured — M1 | fixed after M1 | failed runs and silent-failure reports per week |

The candidate "duplicated surfaces retired" is withdrawn: the old applications are left untouched
(D4), so this programme does not retire them and cannot claim their retirement as a benefit. The
flow measures remain, and M1 still measures them while the old practice runs.

No benefit profile is created until M1 measures the baseline while the old applications still run.
An unmeasured baseline is reported `unmeasured`, never zero.

## 3. Cost, timescale and effort

Unmeasured. M1 inventories the surfaces and M2 estimates the delivery; the programme brief is
re-baselined at the tranche-14 review with those measurements. The known cost classes are: the
v1 content gap (`produce.still`, `produce.qc`, the unresolved text/asset/audio phases), the
marketing and sales domain actions, the native typed-card model, and any confirmed
autonomy-governance gap. Video/render is in v1 through the tenant's external provider (D10, which
supersedes D7's exclusion in part); `produce.render` is deferred to M5V (#1749) under CR-M5T-004.
There is no growth refactor, no CRM fork,
no data migration and no decommission of the old applications.

## 4. Risks

| Risk | Impact | Response |
|---|---|---|
| The current applications' behaviour is not trustworthy | a ported feature may be a hallucinated or broken one | M1 classifies every surface keep/refactor/drop/reuse with evidence; drops are signed |
| The old applications stay in service and drift | conveyor cannot claim their retirement as a benefit | input-only posture (D4); conveyor takes no dependency; the flow is measured on its own |
| Autonomy-governance coverage is assumed | the growth surface is not actually covered | `M0/autonomy-governance-coverage.md` records covered/partial/absent; M2 designs only a confirmed gap |
| Content toolset gap | marketing/sales flows cannot produce or QC their assets | M5A delivers `produce.still` and the text/audio path; M5B delivers `produce.qc` and the analysis procedures |
| Video/render is assumed in scope | delivery waits on a capability that does not exist yet | D10 puts video in v1 through tenant-registered external providers and defers `produce.render` to M5V (#1749, CR-M5T-004); the live leg stays blocked until a provider is designated |
| Autonomous spend runs away | paid generation has no ceiling | D9 gives each programme a budget; the server refuses or routes to a person |
| Licensing and metering drift | paid renders without a gate | M2 designs the gates; M3/M4 accept only metered paths |
| Scope spread across four old applications | delivery stalls | the dossier's tranches and the tranche reviews decide continue/pause/stop |
| The big design misses the mark | implementation starts on a wrong design | fresh-agent validation and the owner's implementation decision (D6) |

## 5. Delivery options

1. **Do nothing.** The old applications keep running: duplicated surfaces, silent cross-application
   failures and unreviewed code continue; the w2v services keep their own control plane. Rejected
   by the owner's direction.
2. **Lift and shift.** Rewrite the existing behaviour as-is. Rejected: the existing behaviour is
   the thing being distrusted, and "fully refactored" is the owner's instruction.
3. **Objective-first rebuild in conveyor (chosen).** Define the capability from the objective,
   audit the old applications for capabilities worth carrying, build them as conveyor actions and
   procedures, keep only the dependencies that earn their place, and leave the old applications
   untouched (D4).
4. **Buy a marketing suite.** Not considered: the differentiator is the conveyor operating model
   and the w2v production toolset already absorbed.

## 6. Candidate projects and timing

| Tranche | Projects | When |
|---|---|---|
| 14 | M0 definition; M1 as-is audit; M2 full capability design | now, after this registration |
| 15 | M3 sales; M4 marketing; M5A content creation; M5B content analysis; M5C website review/redesign; M6 native cards and the confirmed governance gap | after the tranche-14 review and the owner's implementation decision |
| 16 | M7 w2v service retirement | after the tranche-15 review |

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
