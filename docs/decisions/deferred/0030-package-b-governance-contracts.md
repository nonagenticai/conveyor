# 0030 — Package B governance contracts: the absorbed review decisions

Status: Accepted · Date: 2026-12-10 · Owner decisions: 2026-12-10 · Review:
`docs/reviews/2026-12-10-package-b-design-review.md` · Unit: #2124 (work package B, P0) ·
Absorbs: #2089, #2090, #2091, #2092 · Spec: `docs/SPEC_V2.md` §7, §8.2–§8.3, §11, D62, D63 ·
Related: ADR 0012 (no deferrals), ADR 0028

## Context

Work package B absorbs four units whose closure reviews record findings that are still carried
rather than settled: the T9 architecture findings (#2089), the T10/T2/S20/T16 governance and
benefits findings (#2090), the T4/S03/S10/S06d/T7/T8 agent-layer findings (#2091), and the
T13/T14/T15 toolkit-catalogue findings (#2092). P0 requires a recorded design review of each
subject and a disposition for every gap before the build absorbs them.

The design review (`docs/reviews/2026-12-10-package-b-design-review.md`) measured the live state
at `main@f823ff9baa` with the commands it cites. The findings that matter for the decision:

- no `architecture.*` action creates an `artifact_type`, and the four claimed lifecycle literals
  have no emission site;
- `programme_cadence` and `cadences.create|update|delete|list|approve_plan|materialise|
  credit_demo|credit_list` exist, but `cadences.plan|demo|retro|refine` and
  `benefits.strategy|realization_plan|report` do not, and `wbs_node.planned_cadence_id` is
  absent;
- `coach_remedy` (`crates/actions/src/coach.rs:1398`) and
  `uq_coach_interruption_open` (`migrations/0057_coach.sql:70`) exist, but the T4-AM-01 matrix is
  not enforced cell-by-cell and the lease race is unproven for 32 distinct users;
- eight `tools.*` actions exist, none authors, promotes or binds a toolkit; `tool_binding` has
  no production writer; the four draft toolkits (`worker_management`, `billing`, `artifacts`,
  `retrieval`) are covered natively elsewhere in the conveyor.

## Decision

1. **Tranche 9 is authorised.** The sponsoring group authorised tranche 9 on 2026-12-10; the S20
   closure review's `project_in_unauthorised_tranche:S20` P0 clears on that authorisation. This
   is a programme act, not a code change.

2. **The T16 delivery-contract request is raised and signed.** The request is recorded against
   T16 and its Board approval is signed on 2026-12-10. The 2026-11-23 claim of a live contract
   and compliant Phase-G is marked superseded and stands as unedited history.

3. **The cadence execution actions are built from this review.** The registry gains
   `cadences.plan`, `cadences.demo`, `cadences.retro`, `cadences.refine`, `benefits.strategy`,
   `benefits.realization_plan` and `benefits.report`, each an `ActionSpec` over the existing
   `programme_cadence`/programme/WBS rows, and `wbs_node.planned_cadence_id` is added so a later
   PI does not re-select a planned item. The cadence design is recorded in the review's
   "#2090 cadence design" subsection.

4. **The designed approval row is the demo record, not `programme_demo_credit`.** The
   `cadences.demo` action and the credit read use the designed approval row. The
   `programme_demo_credit` table's use as the demo record is retired and the existing
   `cadences.credit_demo`/`credit_list` verbs are reconciled at the build.

5. **The broker is the only job path.** `tools.call` (§11.3) is the only way a conveyor-internal
   run reaches a job backend. External actions do not run beside it as a second path; the twelve
   V1 external actions migrate onto toolkit operations (TOOL.17's decision row).

6. **The four draft toolkits' dispositions.** All four are covered natively and are kept drafts
   outside the published gate:

   | Draft | Native coverage | Disposition |
   |---|---|---|
   | `worker_management` | conveyor durable queue (`crates/store/src/jobs.rs:126 claim`, `crates/actions/src/workers.rs:75 workers_list`); §11.2 says it is legacy and not bound | accepted — keep draft, no promotion |
   | `billing` | `crates/actions/src/metrics/mod.rs:1144 billing_summary` over the ledger (#46, D52); `billing_service` remains the charging system | accepted — keep draft, no promotion |
   | `artifacts` | `crates/actions/src/documents/artifacts.rs:52 artifacts_list` + §11.10 direct-MinIO adapter (D57) | accepted — keep draft, no promotion |
   | `retrieval` | `crates/actions/src/integrations/external.rs:252 retrieval.query` and `crates/actions/src/knowledge/query.rs:58 knowledge_query` | accepted — keep draft, no promotion |

   No draft has "no native coverage"; none is promoted. The reason is recorded here and in the
   review table, so none sits unclassified.

7. **BYO publication works end to end for commercial tenants.** BYO toolkits publish end to end
   under v1-w4a-6 for commercial tenants. Development and owner tenants — `fr-test` plus one
   execution tenant — use the local GPU services instead of a commercial BYO endpoint. This is
   the tenant split the BYO publication test and the spend/binding tests assume.

8. **S06b-R2 mitigation.** The licences service's availability risk and the token-hash cache's
   blast radius remain registered as `S06b-R2`. The mitigation is: licence checks fail closed
   for a new tenant binding while a cached, hash-only token record keeps an already-authorised
   tenant running; the cache carries no plaintext token and is bounded to the tenant's own
   scope; an availability failure opens an incident rather than widening the cache. **Review
   date: 2027-03-10.**

9. **The absorbed gaps are built, not deferred.** Every `refined` disposition in the review is
   carried into work package B: the type-create action and tenancy refusals (#2089); the typed
   benefit/tranche/closure gates, the cadence actions and the T16 record (#2090); the coach
   matrix, lease race, kata handoff and copilot quorum (#2091); the catalogue actions,
   production binding writer, no-endpoint refusal and estate-toolkit probes (#2092). The
   `accepted` dispositions are the owner decisions above or recorded risks; none is a silent
   deferral (ADR 0012).

   The T4-AM-01 class→remedy matrix (#2091) is now enforced cell by cell in `coach_remedy`
   (`crates/store/src/coach.rs` `REMEDY_MATRIX`, read through `resolve_remedy`): a `Refused`
   cell is the typed `coach.remedy_refused` refusal naming the triage class and the remedy, and
   the action never writes a remedy for it. The thirty cells — rows are the five triage classes,
   columns the six remedies — are recorded here, so the "no cell table is recorded" finding is
   closed:

   | Triage class | retry | move | repull | block | ask | note |
   |---|---|---|---|---|---|---|
   | `transient` | Default | Allowed | Refused | Refused | Allowed | Allowed |
   | `conveyor_defect` | Refused | Allowed | Refused | Default | Allowed | Allowed |
   | `job_defect` | Refused | Allowed | Default | Refused | Allowed | Allowed |
   | `project_decision` | Refused | Allowed | Refused | Refused | Default | Allowed |
   | `external` | Refused | Allowed | Refused | Refused | Allowed | Default |

## Consequences

- The T9/T10/T4/T13 closure records stop carrying items with no owner: each is either a build
  item on this package or an owner decision dated 2026-12-10.
- The cadence and demo record move to the designed approval row; the `programme_demo_credit`
  table is no longer the record, and its remaining readers are reconciled rather than duplicated.
- The broker-only decision keeps one call path; the four drafts stay visible as drafts with a
  stated reason, not as an unclassified surface.
- The S06b-R2 mitigation is time-boxed; its 2027-03-10 review either renews it or replaces the
  cache with a licence-availability design.
- The P0 slice is a review and decision record; the code changes it authorises are delivered by
  the remainder of work package B under the normal issue/PR rules.
