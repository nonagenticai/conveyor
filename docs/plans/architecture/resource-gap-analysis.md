---
document: architecture/resource-gap-analysis
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-analysis
related_project: T9, C1, C2
rationale: an evidence-cited gap analysis of the resources behind the capability model, against the updated programme and project plans, so the Board can decide definition and plan changes before the Marketing/Sales and content tranches build.
---

# Resource gap analysis — capabilities against resources

This analysis tests the capability→resource model (`docs/plans/architecture/capability-model.md`)
against the updated programme register and the project plans it maps to. It answers two questions:
are the seventeen capabilities defined well enough for a layered service architecture, and do the
resources each capability needs actually exist, have an owner, and have a delivering project?

## 1. Method

**Chain compared.** For every capability C-01…C-17: the delivering project key(s) in the capability
catalogue (`docs/plans/architecture/capability-model.md` §2), the project row in
`seed/programme.json` (key, track, tranche, status, `measured_status`, `depends_on`, `issues`), the
project's plan/brief and artefact set (`docs/plans/CAPABILITY-PROGRAMME-DOSSIER.md`, the merqi
index `docs/plans/merqi/00-INDEX.md`, and the per-project plans), and the resource the capability
cites in the realization matrix (§4) and service map (§5). The register's status vocabulary was not
re-derived: it was read (`status`, `measured_status`, coverage `status`/`proof`).

**Evidence rule.** Every statement is one of: a resolving path; a `file:line`; or a value read from
a checked-in JSON at this worktree on 2026-12-24. Measured reads used here: `seed/programme.json`
has 75 projects; `docs/design/data/actions.json` has 1419 action names at `version: 1`;
`docs/design/data/issues.json` has 1,840 issues. No runtime probe, no live service call and no
private host, slug or credential appears. A resource that is "absent" means absent from the cited
registry, not necessarily from the estate.

**Severity.** **P1** = blocks a capability or a tranche (the deliverable cannot be built or
accepted as modelled). **P2** = a definition or mapping defect that misstates who delivers or who
is accountable; it can be fixed inside the named plan without blocking delivery.

## 2. Capability definition check

A well-formed capability here has one outcome, an accountable seat in the human-seat catalogue
(`capability-model.md` §3.4, R-H01–R-H12) and at least one delivering project that is a seed row.
Verdict is one of **Sound**, **Definition**, **Seat**, **Delivering set**, **Absent / unproven
service**.

| Capability | Outcome | Seat | Delivering project(s) | Verdict and fix |
|---|---|---|---|---|
| **C-01** Portfolio and programme management | one record-holding outcome | SRO/BCM/PM (R-H01–H03) | T1, T10, T11 | **Sound** |
| **C-02** Architecture management | one | programme architect (R-H04) + Architecture Board — the Board is a `governance_body` row, not a seat | T9, T19F, T20 | **Seat**: name the Board's chair/sitting seat in §3.4 |
| **C-03** Project delivery | one | project manager/PM job (R-H06) | T3, T6, T10 | **Sound** |
| **C-04** Work-package completion | one | implementer/bound job (R-H10) | T0, T1, T18 | **Sound** |
| **C-05** Decision forums | one | "meeting chair" — no R-H row; `governance_body` is a row, not a seat | T19, T19F | **Seat**: add the chair seat and stop naming a data object as accountable |
| **C-06** Accountability (RACI) | one | RACI `A` (R-H12) | T20 (sole; seed `active`, `measured_status` null) | **Sound** (watch: single, unmeasured delivering project) |
| **C-07** Measurement and improvement | four steps (baseline→analyse→version→adopt) | quality manager/kata owner (R-H05, R-H08) | T5, T11, S17–S21, C1, C2 | **Definition**: narrow to the adoption decision as the outcome; instrumentation is the enabler |
| **C-08** Tool governance | one | "toolkit owner per service" — no R-H row | T13, T14, T15 (omits M5T) | **Seat + Delivering set**: add the toolkit-owner seat; add M5T (per-tenant endpoint/credential registry) |
| **C-09** Software delivery | one | "development job; release gate" — a gate is not a seat | T6, T13, T16 | **Seat**: name the release-manager seat instead of the gate |
| **C-10** Marketing | one | "M4/M6 accountable seat" — generic, not an R-H row | M4, M6, BLOG-PROGRAMME | **Seat + Delivering set + Unproven service**: drop M6 (paused CRM-gap project); map to R-H12; AS-31's families exist (`campaign.*` 3, `lead.*` 7) but M4 measures 0/0/0 (`planned`) |
| **C-11** Sales | one | "M3/M6 accountable seat" — generic | M3, M6 | **Seat + Delivering set + Unproven service**: drop M6; AS-33's family exists (`sales.*` 2) but M3 measures 0/0/0 (`unproven`) and C-11 is `DEFERRED` |
| **C-12** Content production | broad list (text, documents, stills, audio, website, studio) | "M5A/M5T/M5V/ASSET accountable seat" — project keys in a seat cell | M5A, M5T, M5V, ASSET, BLOG-PROGRAMME | **Definition + Delivering set**: remove "website content" (C-15 owns it); ASSET is an architecture-asset register, not production; M5T is C-08 |
| **C-13** Content analysis | one | "M5B accountable seat" — generic | M5B | **Seat**: map to R-H12 |
| **C-14** Website review and redesign | one | "M5C accountable seat" — generic | M5C, W1 | **Delivering set + Seat**: W1 authors/publishes (C-15), it does not review/redesign; map the seat |
| **C-15** Web presence | one | "W1 accountable seat" — generic | W1 | **Seat**: map to R-H12 |
| **C-16** Knowledge and memory | one | "knowledge owner; T8 job" — a project key in a seat cell | T8, T16, S17–S21 | **Delivering set + Seat**: S15 is the project literally named "Capability, knowledge and memory" and is omitted; S17–S21 are measurement instruments |
| **C-17** Agent integration | one | "A1 accountable seat; channel owner" — neither an R-H row | A1, T0, T19 | **Delivering set + Seat**: the MCP surface is S06b/S06c and channels are S06d; T19 is decision forums; A1 is a document-only record |

**Summary.** 13 of 17 capabilities need a fix: 2 definitions (C-07, C-12); 11 capabilities name an
owner seat that is not an R-H row (C-02, C-05, C-08, C-09, C-10, C-11, C-13, C-14, C-15, C-16,
C-17); and 7 delivering-set errors (C-08, C-10, C-11, C-12, C-14, C-16, C-17). Two capabilities —
C-10 and C-11 — have action families but no measured delivery (M3/M4 0/0/0; see P1-01). C-01,
C-03, C-04 and C-06 are sound as defined.

## 3. Resource gap findings

### P1 — blocks a capability or a tranche

**P1-01 — Marketing and Sales have action families but no measured service.**
- **Resource:** the action family / application service (`R-A05` registry and the AS row).
- **Capability:** C-10, C-11; business services BS-10, BS-11.
- **Projects:** M3 (#2453), M4 (#2454), both seed `active`, tranche 15.
- **Gap:** unmeasured delivery. `docs/design/data/actions.json` (1419 names, version 1) carries
  `campaign.*` (3: `campaign.create`, `campaign.get`, `campaign.list`), `lead.*` (7) and
  `sales.*` (2: `sales.advance`, `sales.approve`). The model now records AS-31 and AS-33 against
  those families (`capability-model.md` §5.3) while their delivery projects M3 and M4 still
  measure 0 actions / 0 modules / 0 tables (M3 `unproven`, M4 `planned`), and C-11 is `DEFERRED`.
  The service-level BDDs exist (`services/AS-31-marketing-campaign-and-lead-intake.md` and
  `services/AS-33-sales-lead-to-order.md`; 44 service documents / 177 scenarios, no `Verify:` line
  is `to create`), while the measured delivery stays 0/0/0.
- **Evidence:** `capability-model.md` §5.3; `docs/design/data/actions.json` (read);
  `docs/plans/architecture/current-state.md` §2.3–§2.4; `seed/programme.json` M3/M4 rows;
  `docs/plans/merqi/M0/briefs/M3-sales-capability.md`, `M4-marketing-capability.md`.
- **Remedy:** in M3/M4, close the service contract choice over the served families
  (`cards.*`/`card_types.*`/`custom_fields.*` typed-card path or the `campaign.*`/`lead.*`/
  `sales.*` actions) and the service-level BDD (`@verify`) per scenario, so the measured triple
  is non-zero and the acceptance lines turn green. Do not claim #2453/#2454 delivered while the
  measured triple is 0/0/0.

**P1-02 — Entitlement and metering are unbound; the licence prerequisite is unowned.**
- **Resource:** R-T09 `licenses`/`billing_service` (`capability-model.md:112`).
- **Capability:** C-08 (tool governance, credential/effect/budget), C-11, C-12 (spend).
- **Projects:** M5T (#2441), M3 (#2453), M5A (D5), M5V.
- **Gap:** unlicensed/unowned. §4 cites R-T09 only for C-01 and C-07
  (`capability-model.md:166,172`). C-08 owns credential profiles and the `tool_call` ledger but
  does not cite entitlement, and its delivering set omits M5T (`:76`), although M5T's own brief
  makes "platform exposure and licences as a recorded prerequisite"
  (`docs/plans/CAPABILITY-PROGRAMME-DOSSIER.md:373`; `M5T-content-tool-estate.md`). M3.3 requires
  a licence gate and metering before spend (`dossier:163`); M5A.5 requires a per-programme budget
  (`dossier:249`).
- **Evidence:** as above; `capability-model.md:112,166,172`; `docs/SPEC_V2.md:1544` (charging and
  entitlement owner).
- **Remedy:** add R-T09 serving edges to C-08, C-11 and C-12; add M5T to C-08's delivered-by set;
  add an acceptance criterion to M5T (a tenant's licence app key is registered and one paid call
  is metered) and to M3/M5A (the gate refuses before spend). Treat "licence app key registered" as
  a prerequisite of #2441/#2453, not a later integration.

**P1-03 — `laya` is an orphan resource: the System-1 rung is not attached to any capability.**
- **Resource:** R-T05 `laya` (`capability-model.md:108`, TS-05 at `:263`).
- **Capability:** the choice/score path behind C-02, C-04, C-06 and C-17.
- **Projects:** T2 (built), T13; every service BDD that takes a decision.
- **Gap:** unowned. No row of the §4 realization matrix cites R-T05 (`:166-182`). The technology
  is catalogued and appears only as TS-05 for AS-21 (eval/benchmark), yet the decision ladder L0–L3
  makes it the L1 rung for every selection/score decision (`programme-architecture.md:131-133`;
  `docs/SPEC_V2.md:1567`).
- **Evidence:** `capability-model.md:108,166-182,263`; `programme-architecture.md:131-133`;
  `docs/SPEC_V2.md:1567`.
- **Remedy:** either add `serving` edges from R-T05 to the capabilities that decide, or add one
  sentence to §7 stating that laya serves the executor (not a capability) — and make the per-service
  BDD's fail-closed scenario name the laya dependency. Do not leave it both catalogued and unlinked.

### P2 — definition or mapping defects

**P2-04 — Capability owner seats are missing from the human-seat catalogue.**
- **Resource:** R-H01–R-H12 (`capability-model.md:134-146`).
- **Capability:** C-02, C-05, C-08, C-10, C-11, C-13, C-14, C-15, C-16, C-17.
- **Projects:** T9/T19/T20, T13, M3/M4, M5B, M5C, W1, T8, A1.
- **Gap:** unowned. The catalogue names "meeting chair", "toolkit owner per service", "knowledge
  owner", "channel owner" and "M4/M6/M5B/M5C/ASSET accountable seat"; none is an R-H row. R-H11
  (tenant seat holder) and R-H12 (accountable seat) are generic.
- **Evidence:** `capability-model.md:70,73,76,78-85` vs `:134-146`.
- **Remedy:** add the named seats as R-H13… rows, or rewrite each capability's owner cell to
  "accountable seat (R-H12)" and put the specific seat in the project plan. Never put a project key
  (`ASSET`, `T8`, `M5T`) in a seat cell.

**P2-05 — C-16's delivering set omits S15 and includes measurement instruments.**
- **Resource/project:** S15 "Capability, knowledge and memory" (`seed/programme.json`, tranche 7,
  closed/built); S17–S21 are benchmark/eval/hillclimb.
- **Capability:** C-16.
- **Gap:** unowned/mis-mapped.
- **Evidence:** `capability-model.md:84`; `seed/programme.json` S15, S17–S21; coverage S15
  `unproven/UNPROVEN`.
- **Remedy:** C-16 delivered-by = S15, T8, T16. S17–S21 belong to C-07.

**P2-06 — C-17's delivering set omits the MCP surface and includes decision forums.**
- **Resource/project:** S06b (agent direct interface), S06c (MCP tasks), S06d (interaction
  connector standard); `projects.execute` and `channels.*` are in the registry.
- **Capability:** C-17.
- **Gap:** mis-mapped.
- **Evidence:** `capability-model.md:85`; `seed/programme.json` S06b/S06c/S06d;
  `docs/design/data/actions.json` (`projects.execute`, `channels.*`).
- **Remedy:** C-17 delivered-by = S06b, S06c, S06d, A1; drop T19.

**P2-07 — M6 is a paused CRM/autonomy project but is listed as delivering Marketing and Sales.**
- **Resource/project:** M6 (`seed/programme.json` `status=paused`, `measured_status=proposed`).
- **Capability:** C-10, C-11.
- **Gap:** wrong owner. M6's own outcome is native CRM cards plus a confirmed autonomy-governance
  gap (`docs/plans/CAPABILITY-PROGRAMME-DOSSIER.md:445-485`); it retires if the reopen finds no gap.
- **Evidence:** `capability-model.md:79,80`; dossier §11; seed M6 row.
- **Remedy:** remove M6 from C-10/C-11's delivered-by, or mark it conditional on the reopen; place
  it in the Implementation & Migration layer.

**P2-08 — C-12/C-14/C-15 overlap, and project keys are used as seats.**
- **Resource:** E02 (shared harness), E05 (product applications); projects ASSET, W1, M5T.
- **Capability:** C-12, C-14, C-15.
- **Gap:** duplicated/ambiguous. C-12 claims "website content" that C-15 owns; C-14 lists W1, which
  is C-15's authoring/publish project; C-12 lists ASSET (an architecture-artefact register) and M5T
  (tool governance).
- **Evidence:** `capability-model.md:80,82,83`; dossier §13 (W1) and §8 (M5C).
- **Remedy:** remove "website content" from C-12; C-14 delivered by M5C only; C-15 by W1; move M5T
  to C-08 and drop ASSET from C-12.

**P2-09 — `apps/media` (R-A04) is an application component placed in the technology column with no
node beneath it.**
- **Resource:** R-A04 (`capability-model.md:96`), R-T08 cluster (`:111`).
- **Capability:** C-12, C-13, C-14.
- **Gap:** layer misclassification / absent node. AS-34, AS-35, AS-38 and AS-39 list R-A04 as a
  "technology service" (`:238-243`), but §3.1 defines it as an application component and no
  technology node or host is shown under it.
- **Evidence:** `capability-model.md:96,238-243`.
- **Remedy:** move R-A04 to the application column and add R-T08 (or the media host) as the node
  beneath it; or restate R-A04 as the application service and give it TS-08.

**P2-10 — The realization matrix understates the cross-cutting record, identity and event
services.**
- **Resource:** R-T01 PostgreSQL, R-T07 Keycloak, R-T03 Redis, R-T08 Kubernetes.
- **Capability:** all.
- **Gap:** matrix incompleteness. R-T01 is missing from C-11, C-13, C-14 and C-15 even though those
  services write documents/rows; R-T07 appears only for C-17 although every capability is
  tenant-authenticated; R-T03 only for C-04; R-T08 only for C-09.
- **Evidence:** `capability-model.md:166-182` vs `:104-111`; `docs/SPEC_V2.md:1533-1547`.
- **Remedy:** add an "all services" statement (T01/T03/T07/T08 serve every capability) to §4, or add
  the explicit edges. This is a model-accuracy fix, not a new dependency.

**P2-11 — Seed issue attribution (resolved at HEAD): #2418 is M5V.**
- **Resource/project row:** M5A, M5V.
- **Capability:** C-12.
- **Gap:** none at HEAD. At authoring `seed/programme.json` listed `2418` under M5A and M5V's
  `issues` was `[1749]`; at HEAD the seed lists `2418` under M5V (`[1749, 2418]`) and M5A no
  longer carries it. `docs/design/data/issues.json` labels #2418 `unit`, `status:ready`, **M5V**;
  the dossier assigns it to M5V's next unit (`dossier:443`) and M5A's next unit is #2416
  (`dossier:254`).
- **Evidence:** `seed/programme.json` M5A/M5V rows (read); `docs/design/data/issues.json` #2418;
  `dossier:254,443`.
- **Remedy:** none at HEAD; the seed has moved `2418` to M5V.

**P2-12 — The Gemba Walk project and `apps/walk` realize no capability beyond C-04.**
- **Resource:** R-A03 `apps/walk` (`capability-model.md:95`); project GEMBA-WALK
  (`seed/programme.json`, closed, `measured_status=planned`; coverage `HONEST-EMPTY`).
- **Capability:** C-04 only (`:169`); the walk is a co-equal surface for every destination
  (`programme-architecture.md:192-197`).
- **Gap:** unowned/orphan.
- **Evidence:** `capability-model.md:95,169`; seed GEMBA-WALK; `docs/plans/GEMBA-WALK.md`.
- **Remedy:** either add R-A03 as a serving resource to the capabilities the walk renders, or state
  in §7 that the walk is a surface (implementation layer), not a capability realizer, and record
  GEMBA-WALK there.

**P2-13 — A1 is a document-only record but carries C-17.**
- **Resource:** A1 / R-E01.
- **Capability:** C-17.
- **Projects:** A1 (seed `closed`, `measured_status=built`; coverage `unproven/HONEST-EMPTY`: 0
  actions, 0 modules, 0 tables).
- **Gap:** unproven resource. C-17's realization rests on a record with no measured surface.
- **Evidence:** `docs/design/data/coverage.json` A1; dossier §15.
- **Remedy:** add a live probe/gate to A1, or reclassify A1 as an implementation artefact and let
  S06b/S06c/S06d carry C-17.

## 4. Layering check

**Business → application.** BS-01…BS-17 map one-to-one to C-01…C-17. Every application service
AS-01…AS-44 sits under a business service, and every application service now names an action family
(`capability-model.md` §5.3): AS-31 has `campaign.*` (3) and `lead.*` (7), and AS-33 has `sales.*`
(2). The gap is delivery rather than the model: M3 and M4 measure 0 actions / 0 modules / 0 tables
(M3 `unproven`, M4 `planned`) and C-11 is `DEFERRED`. The Marketing & Sales domain therefore fails
the proof test until P1-01 is fixed.

**Application → technology.** Every application service with an action family names at least one
technology service (AS-31 and AS-33 name TS-01). Two caveats: AS-34/35/38/39 name R-A04, an
application component, in the technology column (P2-09); and AS-36/37/40/41 omit R-T01 although they
write or read conveyor rows (P2-10). The technology catalogue itself is complete for the modelled
domains: TS-01…TS-09 cover record, object, event, generation, choice, knowledge, identity,
workload and entitlement.

**Unmeasured services and the layer.** AS-31 (campaign/lead intake) and AS-33 (sales lead-to-order)
name served action families and TS-01, so the layer is modelled; what blocks C-10/C-11 is the
unmeasured delivery (M3/M4 0/0/0; C-11 `DEFERRED`). AS-40 (publication seam), AS-41 (knowledge
query) and AS-43 (MCP task surface) also have families and now carry service-level BDDs in
`docs/plans/architecture/services/` (`capability-model.md` §6); their acceptance is defined by those
BDDs and none is deferred in `service-catalogue.md` §3.2.

**Verdict.** The business→application separation now holds for all 17 capabilities, though
C-10/C-11 still lack measured delivery; the application→technology column is misdrawn for the
content services that use R-A04 (P2-09). Fixing P1-01 and P2-09 restores the model.

## 5. Plan impacts

| Plan file | Change required | Reason |
|---|---|---|
| `docs/plans/architecture/capability-model.md` | §2: narrow C-07 and C-12; correct delivered-by for C-08/C-10/C-11/C-12/C-14/C-16/C-17. §3.4: add the named owner seats or map to R-H12. §4: add R-T05/R-T09 and the cross-cutting T01/T03/T07/T08. §5.3: record the service acceptance for AS-31/AS-33 (service BDDs delivered; M3/M4 delivery rows still unmeasured) | P1-01, P1-02, P1-03, P2-04…P2-10 |
| `docs/plans/architecture/programme-architecture.md` | §4/§5: record the M3/M4 application service acceptance over the served families; §7: state licences/metering, laya and identity as cross-cutting technology services | P1-01, P1-02, P1-03 |
| `docs/plans/merqi/M0/briefs/M3-sales-capability.md` | Record the service contract choice (typed-card path or the served `sales.*` family) and close its BDD acceptance; name the licence app key | P1-01, P1-02, P2-07 |
| `docs/plans/merqi/M0/briefs/M4-marketing-capability.md` | Same: close the campaign/lead service BDD acceptance over the served families; name the accountable seat | P1-01, P2-07 |
| `docs/plans/merqi/M0/briefs/M5T-content-tool-estate.md` | Add "a tenant licence app key is registered and one paid call is metered" to D5 | P1-02 |
| `docs/plans/merqi/M0/briefs/M5A-content-creation.md` | Cite R-T09 in D5 (budget) and name the licence gate | P1-02 |
| `docs/plans/merqi/M5V/video-editor-design.md` | Name the tenant service's licence app in the tenant-resolution path | P1-02 |
| `docs/plans/inception/W1/00-project-brief.md`; `docs/plans/web-presence.md` | Record the AS-40 service-level BDD (#2457): page-spec → harness contract (delivered: `docs/plans/architecture/services/AS-40-publication-seam.md`) | capability-model §6 |
| `seed/programme.json` | Move `2418` from M5A to M5V; regenerate coverage (resolved at HEAD: `2418` is under M5V) | P2-11 |
| `docs/plans/GEMBA-WALK.md`; `programme-architecture.md` §8 | Declare the walk a surface (implementation layer), or add R-A03 to the capabilities it renders | P2-12 |
| `docs/plans/merqi/M0/briefs/M6-growth-and-twenty.md` | State M6 does not deliver C-10/C-11; capability model drops it | P2-07 |
| `docs/SPEC_V2.md` §10.4 | Record the typed-card substitution or the served `campaign.*`/`lead.*`/`sales.*` families in §10.4 | P1-01 |

## 6. What this report does not claim

- **Not delivery status.** Status authority is `docs/design/data/coverage.json` and
  `seed/programme.json` (`docs/SPEC_V2.md` §0.2, §0.7); this report reads them, it does not replace
  them.
- **Not a live measurement.** No probe, run or service call was made. "Absent" means absent from the
  cited registry, not proven absent from the estate.
- **Not a capability re-decision.** The definition fixes are recommendations for the Board and the
  owning projects; this report does not rewrite the catalogue or the seed.
- **Not a full ArchiMate validation.** It tests the derivation in
  `capability-model.md`, not the `models.*` artefact or its profile legality.
- **Not the product runtimes, the shared harness or the agent platform.** They remain external
  (D80–D82, D81/D59), as the model states.
- **Not a plan for the unmodelled projects.** M1, M2, M7, PLATFORM, DESIGN-PUBLISH, SPEC-V2 and
  GEMBA-WALK are definition/implementation or platform rows; they are outside the capability
  catalogue by design, except for the GEMBA-WALK surface note (P2-12).
