---
document: evidence/architecture-preliminary/rcda-runway-backlog-prepared
version: 2
status: executed
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: evidence
related_project: T9, T16, T17
live_readback: 2026-12-29
rationale: live evidence for the architecture-runway enabler backlog over enabler_kind, nonfunctional_requirement and trace_link, grounded in the recorded ART.16 duplicate maturity group concern; executed 2026-12-29 in tranche 01a1e9e0-ced2-7769-b12f-f6fba0997914 — feature RUNWAY-ART16 01a2c1cc-239d-79d0-a109-975638e8a28b, artefact 01a2c1cc-38c8-7fdf-b830-013635a1cc3d, NFR NFR-ART16-UNIQUE-GROUP 01a2c1cc-4eb6-7282-b42c-6ecea02d7fbc, trace link 01a2c1cc-5619-71bf-90d3-05a59535662c.
---

# Architecture runway backlog — live evidence (executed 2026-12-29)

**Status: executed — live read-back 2026-12-29.** One architecture-runway enabler for the
recorded ART.16 duplicate maturity assessment group concern was recorded live in tranche
`01a1e9e0-ced2-7769-b12f-f6fba0997914` (product backlog, beside user features) on 2026-12-29:

| Row | Id | State |
|---|---|---|
| Enabler feature `RUNWAY-ART16` | `01a2c1cc-239d-79d0-a109-975638e8a28b` | `enabler_kind: architecture`, status `active`, version 1 |
| Typed architecture artefact | `01a2c1cc-38c8-7fdf-b830-013635a1cc3d` | ARCH-PRELIM `01a29281-ea0a-765f-8ef6-2b5f0d015b7e`, type `principles_catalog` `01a1f2c1-1399-75fe-b9ec-33018daf4067`, phase `preliminary`, plateau `psa`, kind `catalog`, status `draft`, version 1 |
| NFR `NFR-ART16-UNIQUE-GROUP` | `01a2c1cc-4eb6-7282-b42c-6ecea02d7fbc` | `functional_suitability`, status `proposed`, version 1 |
| Trace link enabler → artefact | `01a2c1cc-5619-71bf-90d3-05a59535662c` | `feature` → `architecture_artifact`, kind `traces` |

Read back: `features.get` returns the enabler (`enabler_kind: architecture`, `key:
RUNWAY-ART16`), `architecture.artifacts_get` returns the artefact (title "Architecture maturity
assessment baseline — duplicate-group integrity (ART.16)", status `draft`, v1),
`nonfunctional_requirements.list` by `feature_id` returns one item (`NFR-ART16-UNIQUE-GROUP`,
`functional_suitability`, target and measurement non-blank, status `proposed`) and
`trace_links.list` reads the same edge from both ends (feature → architecture_artifact). The
artefact stays `draft` v1 and the NFR `proposed` v1 — approval is not claimed. The preparation
of 2026-12-21 is kept as a dated record in §2–§3.

| Field | Value |
|---|---|
| Recorded concern | ART.16 duplicate maturity assessment group, measured in `docs/evidence/t9-live/duplicate-group-20261210T194219Z.json` (`architecture.maturity_list`: identical groups `01a1f2ca-fdf6-7698-b685-e1e94dd454be` and `01a1f2c2-3e8c-730f-906d-cd2baf65722a`, stage `under development (baseline 2026-11-19)`, nine identical dimension scores) |
| Related recorded gap | `docs/plans/architecture/preliminary/architecture-skills-framework.md` §5 gap (2): the skills-assessment catalogue link and `owner_role` are present in code and migration 0236, pending deployment and live proof |
| Enabler | `enabler_kind: architecture` feature `RUNWAY-ART16` in the product backlog (tranche `01a1e9e0-ced2-7769-b12f-f6fba0997914`), carried beside user features — never a shadow backlog |
| Requirement | measurable `nonfunctional_requirement` scoped to the enabler feature (`quality_attribute: functional_suitability`, non-blank `target` and `measurement`) |
| Trace | `trace_link` from the enabler `feature` to the typed `architecture_artifact` it builds (`kind: traces`) |
| Actions | `features.create`, `architecture.artifacts_create`, `nonfunctional_requirements.create`, `trace_links.create`, read back with `features.get`, `architecture.artifacts_get`, `nonfunctional_requirements.list`, `trace_links.list` |
| Local proof | `bash scripts/ci/tests/rcda_procedure_publication.sh RCDAP.2` (static: committed files only) and `crates/actions/tests/architecture_runway.rs` (instrument proof on ephemeral Postgres) |
| Trigger | conveyor#3155 Part P2 (RCDAP.2); `docs/plans/architecture/preliminary/rcda-practice.md` §3–§4 |

## 1. Recorded concern (not invented)

The ART.16 receipt `docs/evidence/t9-live/duplicate-group-20261210T194219Z.json` records the live
`architecture.maturity_list` output on 2026-12-10: two assessment groups with the same stage
(`under development (baseline 2026-11-19)`) and the same nine dimension scores
(`architecture_process` 3, `it_security` 3, `senior_management` 3, `architecture_development` 2,
`business_linkage` 2, `architecture_communication` 2, `architecture_governance` 2,
`investment_strategy` 2, `operating_unit_participation` 1). `docs/evidence/t9-live/README.md`
records the ART.16 removal path present in code; the duplicate assessment removal and the dated
maturity plan nodes were executed live on 2026-12-29 under #3154. This runway enabler responds to
that recorded concern; it invents no concern beyond the recorded tenant reads.

## 2. Exact action payloads (invoked 2026-12-29)

`features.create` — the architecture enabler in the tranche (product backlog), beside user
features:

```json
{
  "tranche_id": "01a1e9e0-ced2-7769-b12f-f6fba0997914",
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
  "project_id": "01a29281-ea0a-765f-8ef6-2b5f0d015b7e",
  "artifact_type_id": "01a1f2c1-1399-75fe-b9ec-33018daf4067",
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
  "feature_id": "01a2c1cc-239d-79d0-a109-975638e8a28b",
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
  "from_id": "01a2c1cc-239d-79d0-a109-975638e8a28b",
  "to_type": "architecture_artifact",
  "to_id": "01a2c1cc-38c8-7fdf-b830-013635a1cc3d",
  "kind": "traces",
  "meta": {
    "concern": "ART.16",
    "evidence": "docs/evidence/t9-live/duplicate-group-20261210T194219Z.json"
  }
}
```

## 3. Read-back steps (executed 2026-12-29)

1. Read the enabler with `features.get` (`{"id": "01a2c1cc-239d-79d0-a109-975638e8a28b"}`):
   `enabler_kind` is `architecture`, `key` is `RUNWAY-ART16`, status `active`, version 1;
   `features.list` (`{"tranche_id": "01a1e9e0-ced2-7769-b12f-f6fba0997914"}`) returns the
   enabler beside the user features of the same tranche.
2. Read the artefact with `architecture.artifacts_get` (`{"id":
   "01a2c1cc-38c8-7fdf-b830-013635a1cc3d"}`): project `01a29281-ea0a-765f-8ef6-2b5f0d015b7e`,
   type `01a1f2c1-1399-75fe-b9ec-33018daf4067`, phase `preliminary`, plateau `psa`, kind
   `catalog`, status `draft`, version 1.
3. Read the requirement with `nonfunctional_requirements.list`
   (`{"feature_id": "01a2c1cc-239d-79d0-a109-975638e8a28b"}`): one item, id
   `01a2c1cc-4eb6-7282-b42c-6ecea02d7fbc`, key `NFR-ART16-UNIQUE-GROUP`, `quality_attribute`
   `functional_suitability`, non-blank `target` and `measurement`, status `proposed`.
4. Read the trace with `trace_links.list`
   (`{"from_type": "feature", "from_id": "01a2c1cc-239d-79d0-a109-975638e8a28b", "to_type":
   "architecture_artifact", "to_id": "01a2c1cc-38c8-7fdf-b830-013635a1cc3d"}`): one edge of
   kind `traces` (id `01a2c1cc-5619-71bf-90d3-05a59535662c`); the reverse read (`{"to_type":
   "architecture_artifact", "to_id": "01a2c1cc-38c8-7fdf-b830-013635a1cc3d"}`) returns the same
   edge id.

## 4. Status and what is claimed

- **Executed 2026-12-29 (live read-back 2026-12-29).** Enabler feature `RUNWAY-ART16`
  `01a2c1cc-239d-79d0-a109-975638e8a28b`, artefact
  `01a2c1cc-38c8-7fdf-b830-013635a1cc3d`, NFR `NFR-ART16-UNIQUE-GROUP`
  `01a2c1cc-4eb6-7282-b42c-6ecea02d7fbc` and trace link
  `01a2c1cc-5619-71bf-90d3-05a59535662c` were recorded and read back in tranche
  `01a1e9e0-ced2-7769-b12f-f6fba0997914`.
- **Historical preparation record (2026-12-21).** At preparation time no tenant row was created
  for this enabler and the payloads carried placeholders resolved at the live call; the live
  acts ran on 2026-12-29.
- **Honest state of the rows.** The typed artefact is `draft` v1 and the NFR is `proposed` v1;
  no approval is claimed for either. The ART.16 duplicate assessment removal and the dated
  maturity plan are #3154's live acts (2026-12-29).
- **Not a callable claim.** `features.create`, `features.get`, `features.list`,
  `architecture.artifacts_create`, `nonfunctional_requirements.create`,
  `nonfunctional_requirements.list`, `trace_links.create` and `trace_links.list` resolve in
  `docs/design/data/actions.json`.
- **Local proof is instrument proof.** `bash scripts/ci/tests/rcda_procedure_publication.sh
  RCDAP.2` is a static check of the instruments, the integration test and this evidence from
  committed files; `crates/actions/tests/architecture_runway.rs` is instrument proof exercising
  the enabler, NFR and trace round-trip against an ephemeral Postgres in CI.
- **Completion row (live read-back 2026-12-29).**

  | Step | Row id | Read-back | Response | Status |
  |---|---|---|---|---|
  | Enabler feature `RUNWAY-ART16` | `01a2c1cc-239d-79d0-a109-975638e8a28b` | `features.get` `enabler_kind: architecture`, active v1 | recorded | executed |
  | Architecture artefact | `01a2c1cc-38c8-7fdf-b830-013635a1cc3d` | `architecture.artifacts_get` draft v1 | recorded | executed |
  | NFR `NFR-ART16-UNIQUE-GROUP` | `01a2c1cc-4eb6-7282-b42c-6ecea02d7fbc` | `nonfunctional_requirements.list` by `feature_id`, proposed v1 | recorded | executed |
  | Trace link enabler → artefact | `01a2c1cc-5619-71bf-90d3-05a59535662c` | `trace_links.list` both ends | recorded | executed |
