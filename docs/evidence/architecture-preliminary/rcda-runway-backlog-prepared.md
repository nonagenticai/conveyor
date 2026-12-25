---
document: evidence/architecture-preliminary/rcda-runway-backlog-prepared
version: 1
status: pending
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: evidence
related_project: T9, T16, T17
rationale: prepared input for a live architecture-runway enabler backlog over enabler_kind, nonfunctional_requirement and trace_link, grounded in the recorded ART.16 duplicate maturity group concern; status pending — not recorded live, live calls pending, no live receipt claimed, no tenant row was created and the tenant backlog read-back is live-pending.
---

# Architecture runway backlog — prepared input (pending)

**Status: pending (live-pending) — not recorded live; live calls pending; no live receipt
claimed; no tenant row was created.** This file prepares one architecture-runway enabler for the
recorded ART.16 duplicate maturity assessment group concern, using the built `enabler_kind`,
`nonfunctional_requirement` and `trace_link` instruments. It records the exact action payloads and
the read-back steps; it records no live `feature` row, no live `nonfunctional_requirement` row,
no live `architecture_artifact` row and no live `trace_link` row in the tenant. The integration
test `crates/actions/tests/architecture_runway.rs` is **instrument proof** against an ephemeral
Postgres, not a tenant read-back; the issue's live Then ("reads back live") is **live-pending**.
The completion table below stays pending.

| Field | Value |
|---|---|
| Recorded concern | ART.16 duplicate maturity assessment group, measured in `docs/evidence/t9-live/duplicate-group-20261210T194219Z.json` (`architecture.maturity_list`: identical groups `01a1f2ca-fdf6-7698-b685-e1e94dd454be` and `01a1f2c2-3e8c-730f-906d-cd2baf65722a`, stage `under development (baseline 2026-11-19)`, nine identical dimension scores) |
| Related recorded gap | `docs/plans/architecture/preliminary/architecture-skills-framework.md` §5 gap (2): the skills-assessment catalogue link and `owner_role` are present in code and migration 0236, pending deployment and live proof |
| Enabler | `enabler_kind: architecture` feature `RUNWAY-ART16` in the product backlog (tranche), carried beside user features — never a shadow backlog |
| Requirement | measurable `nonfunctional_requirement` scoped to the enabler feature (`quality_attribute: functional_suitability`, non-blank `target` and `measurement`) |
| Trace | `trace_link` from the enabler `feature` to the typed `architecture_artifact` it builds (`kind: traces`) |
| Actions | `features.create`, `architecture.artifacts_create`, `nonfunctional_requirements.create`, `trace_links.create`, read back with `features.get`, `nonfunctional_requirements.list`, `trace_links.list` |
| Local proof | `bash scripts/ci/tests/rcda_procedure_publication.sh RCDAP.2` (static: committed files only; prints the live-pending line) and `crates/actions/tests/architecture_runway.rs` (instrument proof on ephemeral Postgres, not a tenant read-back) |
| Trigger | conveyor#3155 Part P2 (RCDAP.2); `docs/plans/architecture/preliminary/rcda-practice.md` §3–§4 |

## 1. Recorded concern (not invented)

The ART.16 receipt `docs/evidence/t9-live/duplicate-group-20261210T194219Z.json` records the live
`architecture.maturity_list` output on 2026-12-10: two assessment groups with the same stage
(`under development (baseline 2026-11-19)`) and the same nine dimension scores
(`architecture_process` 3, `it_security` 3, `senior_management` 3, `architecture_development` 2,
`business_linkage` 2, `architecture_communication` 2, `architecture_governance` 2,
`investment_strategy` 2, `operating_unit_participation` 1). `docs/evidence/t9-live/README.md`
records the ART.16 removal path present in code with the live removal pending; the prepared
dated target plan template `docs/evidence/architecture-preliminary/maturity-target-plan-prepared.md`
is pending (live-pending). This runway enabler responds to that recorded concern; it invents no
concern beyond the recorded tenant reads.

## 2. Exact action payloads (prepared, not executed)

The ids in upper-case placeholders resolve at the live call: the tranche, the owning project,
the standard `artifact_type` row (`principles_catalog`) and the rows created by the earlier
steps.

`features.create` — the architecture enabler in the tranche (product backlog), beside user
features:

```json
{
  "tranche_id": "TRANCHE_ID_TO_RESOLVE_AT_LIVE_CALL",
  "key": "RUNWAY-ART16",
  "name": "Remove the duplicate maturity assessment group and keep the assessment baseline unique",
  "description": "Architecture runway enabler for the recorded ART.16 duplicate maturity group concern: keep one baseline maturity assessment group per stage.",
  "enabler_kind": "architecture",
  "meta": {
    "concern": "ART.16",
    "evidence": "docs/evidence/t9-live/duplicate-group-20261210T194219Z.json",
    "recorded_at": "2026-12-10T19:42:19Z"
  }
}
```

`architecture.artifacts_create` — the typed architecture artefact the enabler builds:

```json
{
  "project_id": "PROJECT_ID_TO_RESOLVE_AT_LIVE_CALL",
  "artifact_type_id": "ARTIFACT_TYPE_PRINCIPLES_CATALOG_ID_TO_RESOLVE_AT_LIVE_CALL",
  "phase_code": "preliminary",
  "plateau": "psa",
  "artifact_kind": "catalog",
  "title": "Architecture maturity assessment baseline — duplicate-group integrity (ART.16)",
  "change_initiative": "Architecture runway — ART.16 maturity baseline integrity",
  "purpose": "The typed architecture artefact the RUNWAY-ART16 enabler builds: the maturity assessment baseline with one retained group.",
  "stakeholders": ["programme architect", "architecture board"],
  "scope": "Architecture maturity assessment baseline",
  "meta": {
    "concern": "ART.16",
    "retained_assessment_id": "01a1f2c2-3e8c-730f-906d-cd2baf65722a",
    "duplicate_assessment_id": "01a1f2ca-fdf6-7698-b685-e1e94dd454be",
    "evidence": "docs/evidence/t9-live/duplicate-group-20261210T194219Z.json"
  },
  "entries": [
    {
      "axis_a": "ART.16",
      "axis_b": "",
      "value": "One retained baseline maturity assessment group 01a1f2c2-3e8c-730f-906d-cd2baf65722a; duplicate 01a1f2ca-fdf6-7698-b685-e1e94dd454be removed",
      "position": 0
    }
  ]
}
```

`nonfunctional_requirements.create` — the measurable NFR scoped to the enabler feature:

```json
{
  "feature_id": "ENABLER_FEATURE_ID_TO_RESOLVE_AT_LIVE_CALL",
  "key": "NFR-ART16-UNIQUE-GROUP",
  "name": "One baseline maturity assessment group per stage",
  "description": "The architecture maturity list returns one baseline assessment group for the recorded stage and no duplicate twin (ART.16).",
  "quality_attribute": "functional_suitability",
  "target": "0 duplicate baseline maturity assessment groups in architecture.maturity_list (count of identical stage and nine-score groups = 0)",
  "measurement": "architecture.maturity_list read-back after the duplicate-group removal: count groups whose stage and nine dimension scores equal another group; the count must be 0",
  "status": "proposed",
  "meta": {
    "concern": "ART.16",
    "evidence": "docs/evidence/t9-live/duplicate-group-20261210T194219Z.json",
    "retained_assessment_id": "01a1f2c2-3e8c-730f-906d-cd2baf65722a",
    "duplicate_assessment_id": "01a1f2ca-fdf6-7698-b685-e1e94dd454be"
  }
}
```

`trace_links.create` — the enabler feature to its typed architecture artefact:

```json
{
  "from_type": "feature",
  "from_id": "ENABLER_FEATURE_ID_TO_RESOLVE_AT_LIVE_CALL",
  "to_type": "architecture_artifact",
  "to_id": "ARCHITECTURE_ARTIFACT_ID_TO_RESOLVE_AT_LIVE_CALL",
  "kind": "traces",
  "meta": {
    "concern": "ART.16",
    "evidence": "docs/evidence/t9-live/duplicate-group-20261210T194219Z.json"
  }
}
```

## 3. Read-back steps (prepared, not executed)

1. Read the enabler with `features.get` (`{"id": "ENABLER_FEATURE_ID_TO_RESOLVE_AT_LIVE_CALL"}`):
   `enabler_kind` is `architecture`; `features.list`
   (`{"tranche_id": "TRANCHE_ID_TO_RESOLVE_AT_LIVE_CALL"}`) returns the enabler beside the
   user features of the same tranche.
2. Read the requirement with `nonfunctional_requirements.list`
   (`{"feature_id": "ENABLER_FEATURE_ID_TO_RESOLVE_AT_LIVE_CALL"}`): one item, key
   `NFR-ART16-UNIQUE-GROUP`, `quality_attribute` `functional_suitability`, non-blank `target`
   and `measurement`; `nonfunctional_requirements.get` returns the same row.
3. Read the trace with `trace_links.list`
   (`{"from_type": "feature", "from_id": "ENABLER_FEATURE_ID_TO_RESOLVE_AT_LIVE_CALL", "to_type": "architecture_artifact", "to_id": "ARCHITECTURE_ARTIFACT_ID_TO_RESOLVE_AT_LIVE_CALL"}`):
   one edge of kind `traces`; the reverse read
   (`{"to_type": "architecture_artifact", "to_id": "ARCHITECTURE_ARTIFACT_ID_TO_RESOLVE_AT_LIVE_CALL"}`)
   returns the same edge id.

## 4. Status and what is not claimed

- **Pending (live-pending) — no tenant row was created.** No tenant row was created by this
  evidence: no live `feature` row, `nonfunctional_requirement` row, `architecture_artifact` row
  or `trace_link` row exists for this enabler in the tenant; no live call ran for this file;
  live calls pending. The tenant backlog read-back is live-pending.
- **No live receipt claimed.** No write-run receipt, response id or tenant row id is recorded in
  this file; the completion table below stays pending until the governed live act runs.
- **Not a callable claim.** `features.create`, `features.get`, `features.list`,
  `architecture.artifacts_create`, `nonfunctional_requirements.create`,
  `nonfunctional_requirements.list`, `trace_links.create` and `trace_links.list` resolve in
  `docs/design/data/actions.json`; preparation is not a claim that any call ran.
- **Local proof is instrument proof, not a live tenant receipt.** `bash
  scripts/ci/tests/rcda_procedure_publication.sh RCDAP.2` is a static check of the instruments,
  the integration test and this prepared evidence from committed files;
  `crates/actions/tests/architecture_runway.rs` is **instrument proof** exercising the enabler,
  NFR and trace round-trip against an ephemeral Postgres in CI. Neither is a live tenant receipt
  and no tenant row was created.
- **Completion row (to fill on the live act).**

  | Step | Row id | Read-back | Response | Status |
  |---|---|---|---|---|
  | Enabler feature `RUNWAY-ART16` | — | `features.get` `enabler_kind: architecture` | — | pending |
  | Architecture artefact | — | `architecture.artifacts_get` | — | pending |
  | NFR `NFR-ART16-UNIQUE-GROUP` | — | `nonfunctional_requirements.list` by `feature_id` | — | pending |
  | Trace link enabler → artefact | — | `trace_links.list` both ends | — | pending |
