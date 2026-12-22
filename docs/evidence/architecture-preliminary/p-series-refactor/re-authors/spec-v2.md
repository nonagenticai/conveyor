---
document: evidence/architecture-preliminary/p-series-refactor/re-authors/spec-v2
version: 1
status: prepared-live-pending
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: evidence
related_issue: 3311
parent_issue: 3120
reviewed_record_type: "statement-of-intent contract (live) and SPEC-V2 rework content pack (Requirements Catalog, Data entity catalogue, Candidate Solutions, Architecture Requirement Catalogue, risk register and related artefacts)"
review_id: 01a2800e-a419-704e-9ba9-1425db10df30
contract_id: 01a2800e-332c-75a1-8e14-aa98d1f89e8c
level: compliant
stale_namespace: spec_v2_s3
stale_ids: [P1, P2, P3, P4, P5, P6, P7, P8, P9, P10, P11]
replacements: {P1: AP-11, P2: AP-01, P3: AP-02, P4: AP-03, P5: AP-04, P6: AP-05, P7: AP-06, P8: AP-07, P9: AP-08, P10: AP-09, P11: AP-10}
crosswalk: "docs/architecture/principles/catalogue.v5.json crosswalk.spec_v2_s3; docs/SPEC_V2.md §15.1 D100"
rationale: "prepared offline re-author payload for live compliance review 01a2800e-a419-704e-9ba9-1425db10df30 (SPEC-V2, compliant, conveyor#3311); post-refactor (PF-1 v5 AP-01…AP-33) version only — the live re-author is a governed live act, stays live-pending; immutable record re-versioned not edited; live DB verification pending; no review level change; no waiver."
gaps: []
source_evidence:
  - path: "docs/evidence/rework/SPEC-V2/post-live-readback.json"
    citation: "principles P1–P11"
  - path: "docs/evidence/rework/tranche-0/rework-content-SPEC-V2.json"
    citation: "one record per fact (P1)"
  - path: "docs/evidence/standards-authoring/contracts/statement-of-intent/SPEC-V2.json"
    citation: "principles P1–P11"
  - path: "docs/evidence/rework/SPEC-V2/reissue-review-record.json"
    role: "review record source (committed local snapshot)"
  - path: "docs/evidence/rework/SPEC-V2/reissue-review-record-input.json"
    role: "review input source (committed local snapshot)"
---

# Prepared re-author payload — SPEC-V2 (review `01a2800e-a419-704e-9ba9-1425db10df30`, issue #3311)

**Status: prepared-live-pending.** This offline payload rewrites the retired SPEC §3 principle
citations in the reviewed record of live compliance review `01a2800e-a419-704e-9ba9-1425db10df30` through
`crosswalk.spec_v2_s3` (`docs/architecture/principles/catalogue.v5.json`; `docs/SPEC_V2.md` §15.1
D100, PF-1 v5 `AP-01…AP-33`). It is a **prepared** draft only: the live re-author is a governed
live act through the `documents.*` / `architecture.*` action path and stays **live-pending**; no
live database row was read or written and live DB verification is pending.

**Immutable-record rule:** the approved compliance review row and its reviewed record are
immutable approved history and are never edited in place. The refactor records a **new
document/version** through the governed action path. **No review level change** — the recorded
level `compliant` is unchanged. **No waiver is granted** (owner decision R-03,
`docs/conveyor-strategy-architecture-2026-12-19/DECISION-REGISTER.md` §1/§1a: no waiver; refactor
from written reports that become GitHub issues).

## Mapping

| Field | Value |
|---|---|
| Project | `SPEC-V2` |
| Review id | `01a2800e-a419-704e-9ba9-1425db10df30` |
| Contract id | `01a2800e-332c-75a1-8e14-aa98d1f89e8c` |
| Recorded level | `compliant` |
| Related issue | conveyor#3311 (`docs/evidence/architecture-preliminary/prepared-issues/refactor-spec-v2.md`) |
| Parent | conveyor#3120 (R-03) |
| Reviewed record type | statement-of-intent contract (live) and SPEC-V2 rework content pack (Requirements Catalog, Data entity catalogue, Candidate Solutions, Architecture Requirement Catalogue, risk register and related artefacts) |
| Stale namespace | `spec_v2_s3` |
| Crosswalk | `docs/architecture/principles/catalogue.v5.json` `crosswalk.spec_v2_s3`; `docs/SPEC_V2.md` §15.1 D100 |
| Status | prepared-live-pending |

| Retired id | Replacement (AP-##) | Entry short name |
|---|---|---|
| `P1` | `AP-11` | One record per fact; one model, store, registry |
| `P2` | `AP-01` | Decision ladder |
| `P3` | `AP-02` | Card, action and evidence |
| `P4` | `AP-03` | Independent approval (dual control) |
| `P5` | `AP-04` | Measurement before adoption |
| `P6` | `AP-05` | Meta-jobs are ordinary jobs |
| `P7` | `AP-06` | Builds itself under its own gates |
| `P8` | `AP-07` | Fail closed on missing configuration |
| `P9` | `AP-08` | Model calls ledgered and budgeted |
| `P10` | `AP-09` | No speculative aggregates |
| `P11` | `AP-10` | Tenant configuration over code |

## Source evidence

- `docs/evidence/rework/SPEC-V2/post-live-readback.json` — citation `principles P1–P11`
- `docs/evidence/rework/tranche-0/rework-content-SPEC-V2.json` — citation `one record per fact (P1)`
- `docs/evidence/standards-authoring/contracts/statement-of-intent/SPEC-V2.json` — citation `principles P1–P11`

## Rewritten record draft

Each block below is verbatim from the committed source except that each retired SPEC §3 principle
citation is rewritten through `crosswalk.spec_v2_s3`, preserving sentence structure. All other
record content is unchanged; the new version re-uses the source text verbatim elsewhere.

**Rewritten record draft — `docs/evidence/standards-authoring/contracts/statement-of-intent/SPEC-V2.json` `body.Measures of effectiveness` and `docs/evidence/rework/SPEC-V2/post-live-readback.json` `contracts_list.items[2].body.Measures of effectiveness` (live Statement of Intent `01a23f95-1228-777f-a3c7-34a29fe1aae6`, v2 — identical text)**

<!-- rewritten-draft:start -->
The spec's own acceptance is the §12 delivery plan: each T-slice's gate is executable, and T12 is the one-organisation-loop acceptance — one tenant runs request → PM → delivery jobs → coach interruption → kata → development project → deploy → operations incident → lesson, all audited within budget, with one benefit baselined before its transition and measured after it with the delta attributable to the operational area. The §3 principles crosswalked to PF-1 v5 AP-01–AP-11 state their enforcement, and §14's risks R1–R20 each carry a mitigation; §8.6 explicitly claims no TOGAF, SAFe, PMP or MSP certification.
<!-- rewritten-draft:end -->

**Rewritten record draft — `docs/evidence/rework/tranche-0/rework-content-SPEC-V2.json` field `artifacts[0].entries[3].axis_b` (verbatim except each retired P-id citation rewritten through crosswalk.spec_v2_s3)**

<!-- rewritten-draft:start -->
The conveyor develops and operates itself under its own gates (D34, AP-06)
<!-- rewritten-draft:end -->

**Rewritten record draft — `docs/evidence/rework/tranche-0/rework-content-SPEC-V2.json` field `artifacts[0].body` (verbatim except each retired P-id citation rewritten through crosswalk.spec_v2_s3)**

<!-- rewritten-draft:start -->
## Metadata

Retrospective matrix artefact for SPEC-V2, authored 2026-11-26 from the facts brief, the plan `docs/SPEC_V2.md` and the rework note `docs/evidence/rework/SPEC-V2.md`. Phase a, plateau psa, kind matrix. Owner: the programme architect under the #526 rework delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; reviewer: the Architecture Board; consumers: the sponsoring group, the programme office and the tenant's delivery jobs.

## Entries

The matrix carries eight positions. The programme owner and sponsor decides whether the model is adopted and its gates hold. The Architecture Board approves contracts and artefacts (D63, §8.1). The tenant's jobs are informed that positions are catalogued, released and bound (D28, D38). The maintainer sessions are consulted because the conveyor develops and operates itself under its own gates (D34, AP-06). The five first departments — delivery, verification, operations, project office and improvement — are consulted (§4.6). The agent platform is informed that it is a front end over MCP (D33, D59); AHTAPol and w2v are consulted as separate tenants and industries (D60); independent reviewers and the public reader monitor the published design (§8.6).

## Links

The artefact carries one typed edge: Requirements catalog — SPEC-V2 (retrospective, 2026-11-21) as dependency. Every edge names another artefact of this pack, so the set has no orphan, and the edge records that the requirements bind the actors named here.

## Document

Purpose: place the actors who hold the operating model so each concern has a named engagement. Scope: the roles the plan itself names — the programme owner, the Board, the departments, the maintainers, the tenants and the front end. The map was reconstructed on 2026-11-26 from §4.6, §8.1 and D33/D59/D60 rather than from a live elicitation; like the Board's charter it lists positions, not persons.
<!-- rewritten-draft:end -->

**Rewritten record draft — `docs/evidence/rework/tranche-0/rework-content-SPEC-V2.json` field `artifacts[1].entries[3].value.objective` (verbatim except each retired P-id citation rewritten through crosswalk.spec_v2_s3)**

<!-- rewritten-draft:start -->
O4 Development projects change the conveyor and its dependency repos through lane, PR, CI, review, merge, deploy and verify, and cannot change the gates that judge them (D34, AP-06, §9.3).
<!-- rewritten-draft:end -->

**Rewritten record draft — `docs/evidence/rework/tranche-0/rework-content-SPEC-V2.json` field `artifacts[1].entries[5].value.objective` (verbatim except each retired P-id citation rewritten through crosswalk.spec_v2_s3)**

<!-- rewritten-draft:start -->
O6 The meta-jobs use the same catalogue, card, run and approval primitives as any other job, and the authority matrix is data rather than hard-coded role logic (D31, AP-05).
<!-- rewritten-draft:end -->

**Rewritten record draft — `docs/evidence/rework/tranche-0/rework-content-SPEC-V2.json` field `artifacts[2].entries[0].value.acceptance` (verbatim except each retired P-id citation rewritten through crosswalk.spec_v2_s3)**

<!-- rewritten-draft:start -->
No concept is stored in two systems; systems join by pinned reference (AP-11, §10.1).
<!-- rewritten-draft:end -->

**Rewritten record draft — `docs/evidence/rework/tranche-0/rework-content-SPEC-V2.json` field `artifacts[2].entries[1].value.acceptance` (verbatim except each retired P-id citation rewritten through crosswalk.spec_v2_s3)**

<!-- rewritten-draft:start -->
No work without a card; no transition without an action; no completion without evidence (AP-02).
<!-- rewritten-draft:end -->

**Rewritten record draft — `docs/evidence/rework/tranche-0/rework-content-SPEC-V2.json` field `artifacts[2].entries[2].value.acceptance` (verbatim except each retired P-id citation rewritten through crosswalk.spec_v2_s3)**

<!-- rewritten-draft:start -->
Dual control on gates, `decided_by_kind`, and an approver who is neither the assignee nor the executor (AP-03).
<!-- rewritten-draft:end -->

**Rewritten record draft — `docs/evidence/rework/tranche-0/rework-content-SPEC-V2.json` field `artifacts[2].entries[3].value.acceptance` (verbatim except each retired P-id citation rewritten through crosswalk.spec_v2_s3)**

<!-- rewritten-draft:start -->
An unresolved binding, pack, prompt source or tool refuses `409 *_not_ready` with `blocking[]` before the first model call or action (AP-07).
<!-- rewritten-draft:end -->

**Rewritten record draft — `docs/evidence/rework/tranche-0/rework-content-SPEC-V2.json` field `artifacts[2].entries[4].value.acceptance` (verbatim except each retired P-id citation rewritten through crosswalk.spec_v2_s3)**

<!-- rewritten-draft:start -->
`inference_call` rows with per-run and per-tenant budgets; exceeding a budget is a refusal before the next call (AP-08, §7.5).
<!-- rewritten-draft:end -->

**Rewritten record draft — `docs/evidence/rework/tranche-0/rework-content-SPEC-V2.json` field `artifacts[2].entries[5].value.acceptance` (verbatim except each retired P-id citation rewritten through crosswalk.spec_v2_s3)**

<!-- rewritten-draft:start -->
A table exists because a named procedure uses it and a metric reads it; an unused aggregate is removed, not defended (AP-09, D40).
<!-- rewritten-draft:end -->

**Rewritten record draft — `docs/evidence/rework/tranche-0/rework-content-SPEC-V2.json` field `artifacts[2].entries[6].value.acceptance` (verbatim except each retired P-id citation rewritten through crosswalk.spec_v2_s3)**

<!-- rewritten-draft:start -->
Every policy, threshold, limit, gate condition and approval kind is a versioned tenant-scoped row with a platform default; code implements mechanisms, never policy values (AP-10, D50).
<!-- rewritten-draft:end -->

**Rewritten record draft — `docs/evidence/rework/tranche-0/rework-content-SPEC-V2.json` field `artifacts[2].body` (verbatim except each retired P-id citation rewritten through crosswalk.spec_v2_s3)**

<!-- rewritten-draft:start -->
## Metadata

Retrospective catalogue artefact for SPEC-V2, authored 2026-11-26 from the facts brief, the plan and the rework note. Phase a, plateau psa, kind catalog. Owner: the programme architect under delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; reviewer: the Architecture Board.

## Entries

The catalogue carries sixteen requirements. R1–R7 state the invariants crosswalked to PF-1 v5 AP-01–AP-11 as constraints. R8–R11 are conditions the model cannot run without: an immutable release, a typed tool effect, a measurable benefit and a governing contract. R12 and R13 are assumptions about the front end and the laya seam. R14–R16 are deltas: V1 amended rather than replaced, the procedural-knowledge amendment of 2026-11-19, and continuous requirements management with the four standard types.

## Links

The artefact carries one typed edge: Driver, goal and objective catalog — SPEC-V2 (retrospective, 2026-11-21) as derivation. Every edge names another artefact of this pack, so the set has no orphan, and the edge traces each requirement to the goal it serves.

## Document

Purpose: state the requirements the operating model must meet, typed as the standard requires. Scope: the invariants of §3, the binding decisions D28–D66 and the amendments V2 makes to V1. Authored retrospectively on 2026-11-26 from the approved 2026-11-21 row; each acceptance line names a check or a refusal the plan defines, so a requirement with no verifiable answer would be visible.
<!-- rewritten-draft:end -->

**Rewritten record draft — `docs/evidence/rework/tranche-0/rework-content-SPEC-V2.json` field `artifacts[3].entries[4].value.note` (verbatim except each retired P-id citation rewritten through crosswalk.spec_v2_s3)**

<!-- rewritten-draft:start -->
Rule → laya → generation → human; an LLM never selects, routes, classifies or approves, and a generated draft has no path to a state transition (D30, AP-01, §7.1).
<!-- rewritten-draft:end -->

**Rewritten record draft — `docs/evidence/rework/tranche-0/rework-content-SPEC-V2.json` field `artifacts[5].body` (verbatim except each retired P-id citation rewritten through crosswalk.spec_v2_s3)**

<!-- rewritten-draft:start -->
## Metadata

Retrospective catalogue artefact for SPEC-V2, authored 2026-11-26 from the facts brief, the plan and the rework note. Phase c, plateau hld, kind catalog. Owner: the programme architect under delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; reviewer: the Architecture Board.

## Entries

The catalogue carries twenty-three entities. Four hold the organisation — industry and department, the job catalogue, the immutable release and the binding. Eleven carry work, the programme and governance: the WBS, the baseline, the cadence, the tranche, the programme baseline, the register, the benefit, the stakeholder, the approval policy, the project dependency and the extended programme. Six carry architecture, decisions, memory and tools, and one carries the meeting as a card with its meeting_type policy, added by the 2026-11-22 ruling.

## Links

The artefact carries two typed edges: Business capability map — SPEC-V2 (retrospective, 2026-11-21) and Solution concept — SPEC-V2 (retrospective, 2026-11-21), both as derivation. Every edge names another artefact of this pack, so the set has no orphan.

## Document

Purpose: name the entities the operating model stores and the owner of each. Scope: the twenty-three entities the plan adds or extends, taken from §4, §5, §7, §8, §10 and §11 and from D28/D29/D38/D49/D62/D63/D66. Authored retrospectively on 2026-11-26; each row records the table and the owner the plan names, and no entity is listed that no named procedure uses (AP-09).
<!-- rewritten-draft:end -->

**Rewritten record draft — `docs/evidence/rework/tranche-0/rework-content-SPEC-V2.json` field `artifacts[14].entries[0].value.evidence` (verbatim except each retired P-id citation rewritten through crosswalk.spec_v2_s3)**

<!-- rewritten-draft:start -->
AP-11 and the ownership matrix at §10.1; a contract test per seam.
<!-- rewritten-draft:end -->

**Rewritten record draft — `docs/evidence/rework/tranche-0/rework-content-SPEC-V2.json` field `artifacts[14].entries[1].value.evidence` (verbatim except each retired P-id citation rewritten through crosswalk.spec_v2_s3)**

<!-- rewritten-draft:start -->
AP-01 and §7.1; the generation result type is not accepted by any transition function.
<!-- rewritten-draft:end -->

**Rewritten record draft — `docs/evidence/rework/tranche-0/rework-content-SPEC-V2.json` field `artifacts[14].entries[2].value.evidence` (verbatim except each retired P-id citation rewritten through crosswalk.spec_v2_s3)**

<!-- rewritten-draft:start -->
AP-10 and D50; a hard-coded policy value is a review finding.
<!-- rewritten-draft:end -->

**Rewritten record draft — `docs/evidence/rework/tranche-0/rework-content-SPEC-V2.json` field `artifacts[14].entries[3].value.evidence` (verbatim except each retired P-id citation rewritten through crosswalk.spec_v2_s3)**

<!-- rewritten-draft:start -->
AP-09 and D40; an unused aggregate is removed rather than defended.
<!-- rewritten-draft:end -->

**Rewritten record draft — `docs/evidence/rework/tranche-0/rework-content-SPEC-V2.json` field `artifacts[14].entries[4].value.evidence` (verbatim except each retired P-id citation rewritten through crosswalk.spec_v2_s3)**

<!-- rewritten-draft:start -->
AP-07; the refusal is 409 with blocking[].
<!-- rewritten-draft:end -->

**Rewritten record draft — `docs/evidence/rework/tranche-0/rework-content-SPEC-V2.json` field `artifacts[14].body` (verbatim except each retired P-id citation rewritten through crosswalk.spec_v2_s3)**

<!-- rewritten-draft:start -->
## Metadata

Retrospective catalogue artefact for SPEC-V2, authored 2026-11-26 from the facts brief, the plan and the rework note. Phase h, plateau hld, kind catalog. Owner: the programme architect under delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; reviewer: the Architecture Board.

## Entries

The catalogue carries seven architecture requirements. AR1 to AR4 and AR6 to AR7 are constraints: one record per fact, no LLM transition path, tenant configuration over code, no speculative aggregate, gates that the system cannot change, and every artefact a typed row with entries and typed links. AR5 is a condition: the system fails closed on missing configuration. Each row names the principle and the enforcement the plan states.

## Links

The artefact carries two typed edges: Requirements catalog — SPEC-V2 (retrospective, 2026-11-21) as derivation and Architecture Change Request Catalogue — SPEC-V2 (retrospective, 2026-11-26) as dependency. Every edge names another artefact of this pack, so the set has no orphan.

## Document

Purpose: state the requirements that constrain the architecture itself, and their types. Scope: AP-11, AP-01, AP-07, AP-09, AP-10, D34, D40, D50 and D63 as §3, §7.1, §8.1, §9.3 and §10.1 state them. Authored retrospectively on 2026-11-26; the requirements are typed with the four standard types, and each names the refusal or the review rule that would make it fail, so none is a statement of intent.
<!-- rewritten-draft:end -->

**Rewritten record draft — `docs/evidence/rework/tranche-0/rework-content-SPEC-V2.json` field `documents[2].body` (verbatim except each retired P-id citation rewritten through crosswalk.spec_v2_s3)**

<!-- rewritten-draft:start -->
# Candidate Solutions — SPEC-V2 (retrospective, 2026-11-26)

## Candidates

Four routes were considered. The first keeps V1 and adds ad-hoc agents, which preserves the working machine and leaves the organisation, cadence and meta-jobs absent. The second adopts a field framework — CrewAI, ChatDev/DevAll or n8n — and inherits their conversation model. The third is V2 as specified: the conveyor owns the whole model in four units, with typed rows and gates. The fourth adds an external executor runtime beside the internal one, and D61 defers it until four stated conditions hold.

## Criteria

The routes are judged on five criteria the plan already fixes: one record per fact (AP-11), so no concept is stored twice; no speculative aggregate (AP-09), so a table exists only because a named procedure uses it and a metric reads it; tenant configuration over code (AP-10), so policies are versioned rows; self-containment (D33), so the conveyor owns its model and the agent platform is a front end; and measurement before adoption (AP-04), so a change is adopted because a held-out instrument moved. A sixth, narrower criterion is honesty of claim: no certification or conformance badge (§8.6).

## Options rejected

Keeping V1 and adding ad-hoc agents is rejected because the organisation spine, the programme cadence, the meta-jobs and the operations perspective do not exist, and the improvement loop has nothing staffing it. The field frameworks are rejected because they build agent conversations, while organisations run on positions, work products, gates, baselines and evidence; the measured n8n estate — 348 workflows, 280 of them the generated card-type by list matrix, each with its own error exits — is the plan's own caution (§1.3, §1.4). The external runtime is deferred, not rejected: D61 names the four conditions, and the seam in T0 preserves the option at near-zero cost.

<!-- rewritten-draft:end -->

**Rewritten record draft — `docs/evidence/rework/tranche-0/rework-content-SPEC-V2.json` field `registers.risk[0].body` (verbatim except each retired P-id citation rewritten through crosswalk.spec_v2_s3)**

<!-- rewritten-draft:start -->
The plan names over-abstraction as R1: four wf_* types served nothing, the generator was deleted, and an aggregate with no caller is cost without benefit. This retrospective row, dated 2026-11-26, records the risk that the job catalogue, release and binding are built before a real tenant's jobs exercise them; AP-09 is the mitigation — a table exists because a named procedure uses it and a metric reads it, and an unused aggregate is removed rather than defended.
<!-- rewritten-draft:end -->

**Rewritten record draft — `docs/evidence/rework/tranche-0/rework-content-SPEC-V2.json` field `registers.risk[0].links.requirements[0]` (verbatim except each retired P-id citation rewritten through crosswalk.spec_v2_s3)**

<!-- rewritten-draft:start -->
docs/SPEC_V2.md — §14 R1 over-abstraction; AP-09 and D40
<!-- rewritten-draft:end -->

**Rewritten record draft — `docs/evidence/rework/tranche-0/rework-content-SPEC-V2.json` field `registers.risk[2].links.requirements[0]` (verbatim except each retired P-id citation rewritten through crosswalk.spec_v2_s3)**

<!-- rewritten-draft:start -->
docs/SPEC_V2.md — §14 R4; AP-01 and §7.1
<!-- rewritten-draft:end -->

## GAPs

- None — every cited source text for this record is committed; no section is missing.

## What this does not claim

- The approved record is immutable; this payload prepares a new document/version for the governed
  action path and never edits an approved record in place.
- No live database row was read or changed; live DB verification is pending.
- No review level change: the recorded level stays `compliant`.
- No waiver is granted for the retired citations.
- The live re-author has not been performed; it remains live-pending.
- Non-principle P-number uses in the source are unchanged: priority labels `P0`/`P1` (for example “no P0/P1 entry”) and the programme project dependency `P0` are not retired principle citations.

## Verify

`bash scripts/ci/tests/p_series_refactor_reports.sh REF.3`
