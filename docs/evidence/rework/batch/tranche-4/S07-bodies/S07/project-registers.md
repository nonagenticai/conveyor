# Project Registers — Requirements, catalogues, revisions, quality scoring, search

## Risks

The record the section derives from, or an explicit absence.

```json
{
  "category": "project-registers",
  "count": 3,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The charter, the Phase-G review, the closure and its review all record that plan \u00a77's seven properties (a)\u2013(g), the six named test targets and the EXPLAIN index check have no run at the snapshot; the close stands on the record-level checks of acceptance/programme/S07.toml alone. The slice could therefore close with a gate that has never refused anything outside this pack's checker.",
      "code": "S07-R1",
      "created_at": "2026-11-28T20:25:59.693613+00:00",
      "id": "01a223d6-0a91-7efb-be56-b1187c53869c",
      "impact": 4,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "R-14 Gate The plan \u00a77 gate names its targets and its index"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "high",
      "programme_id": null,
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "response": "run search_index, s07_assets, s07_requests, s07_store, s07_seed and s07_governance plus the EXPLAIN block in the lane and attach the output to the project's evidence page",
      "review_at": "2026-12-15",
      "severity": "high",
      "status": "open",
      "title": "The plan \u00a77 functional gate has no recorded run",
      "updated_at": "2026-11-28T20:25:59.693613+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "No A/B/C/D numbers and no completion record exist for the 40-query eval. The Phase-G review records the level consistent rather than compliant because recall@5 \u2265 0.75, MRR \u2265 0.60 and B \u2265 C are unmeasured, and the pgvector contingency (loss above 0.05 or C unreachable) cannot be decided without them.",
      "code": "S07-R2",
      "created_at": "2026-11-28T20:25:59.887385+00:00",
      "id": "01a223d6-0b54-71c4-a3b2-3741ee6622fa",
      "impact": 3,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "R-10 Eval A human-labelled 40-query eval set with explicit targets"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "high",
      "programme_id": null,
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "response": "run search_eval with BASELINE=ab, BASELINE=c and GRID=1, record the \u00a75.6 decision on pgvector, and publish the numbers",
      "review_at": "2026-12-15",
      "severity": "medium",
      "status": "open",
      "title": "The \u00a75.6 relevance targets have no measured eval numbers",
      "updated_at": "2026-11-28T20:25:59.887385+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The Technology Standards Catalog records that ts_match_vq and word_similarity_op must be LEAKPROOF or both GIN indexes are dead under FORCE ROW LEVEL SECURITY, and that the 2026-11-08 measurement showed a degraded plan satisfying a loose grep before the check was tightened. No run at the snapshot proves the operators are provisioned.",
      "code": "S07-R3",
      "created_at": "2026-11-28T20:26:00.04493+00:00",
      "id": "01a223d6-0bf0-74cd-9b9e-862c919cb00b",
      "impact": 4,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "R-01 Schema Five \u00a75.1 tables with full tenancy and the trigram indexes",
          "R-09 Search Three ranked arms with SQL-side predicates"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "medium",
      "programme_id": null,
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "response": "re-run the EXPLAIN block under enable_seqscan=off as conveyor_runtime and assert the named GIN index in search_index",
      "review_at": "2026-12-15",
      "severity": "high",
      "status": "open",
      "title": "Both GIN indexes are dead if the trigram operators are not LEAKPROOF",
      "updated_at": "2026-11-28T20:26:00.04493+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Issues

The record the section derives from, or an explicit absence.

```json
{
  "category": "project-registers",
  "count": 3,
  "rows": [
    {
      "baseline_ref": null,
      "body": "Closed in an unauthorised tranche before the tranche review; accepted by the delegate as a retrospective exception under the standing delegation. The project is reworked in its batch and re-closed through the gates.",
      "code": "U3-EXC-S07",
      "created_at": "2026-11-21T01:16:32.794909+00:00",
      "id": "01a1fbad-2d6e-7c68-9968-af101d0acb0c",
      "impact": null,
      "kind": "issue",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "response": null,
      "review_at": null,
      "severity": "P0",
      "status": "accepted",
      "title": "Out-of-sequence closure accepted as a retrospective exception (S07)",
      "updated_at": "2026-11-21T01:16:32.794909+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The Phase-G review records that the snapshot carries no charter, Statement of Architecture Work, delivery contract, artefact set, Phase-G review, closure review, baseline row or linked issue, and meta.issues is empty. This retrospective supplies the record set but creates no GitHub issue link or baseline row for S07.",
      "code": "S07-I1",
      "created_at": "2026-11-28T20:26:00.197465+00:00",
      "id": "01a223d6-0c88-79bf-a137-a3dbe5c70f04",
      "impact": null,
      "kind": "issue",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "response": null,
      "review_at": null,
      "severity": "medium",
      "status": "open",
      "title": "The snapshot carries no linked issue and no baseline row",
      "updated_at": "2026-11-28T20:26:00.197465+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The Data Entity/Data Component Catalog records that outline and outline_node were built by migration 0007 and dropped by 0011 after S00 measured zero usage, while the plan's \u00a710.3 open question still assumes they exist; the plan text and the schema record disagree.",
      "code": "S07-I2",
      "created_at": "2026-11-28T20:26:00.349269+00:00",
      "id": "01a223d6-0d20-77cd-be9e-09a889d64212",
      "impact": null,
      "kind": "issue",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "response": null,
      "review_at": null,
      "severity": "low",
      "status": "open",
      "title": "The plan \u00a710.3 open question still assumes outline and outline_node exist",
      "updated_at": "2026-11-28T20:26:00.349269+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Assumptions

The record the section derives from, or an explicit absence.

```json
{
  "category": "project-registers",
  "count": 2,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The delivery contract judges acceptance against the record at the 2026-11-24 rework snapshot, where project 01a1d039-0d2c-7322-b2f9-4dd041153894 is closed at version 7 and last updated 2026-11-21T01:06:16Z; the checker refuses any id that appears nowhere in that snapshot, so the pack assumes the snapshot is complete and current for S07.",
      "code": "S07-A1",
      "created_at": "2026-11-28T20:26:00.503702+00:00",
      "id": "01a223d6-0dba-7ccf-9012-333f98b7a3ec",
      "impact": null,
      "kind": "assumption",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "held",
      "title": "The 2026-11-24 snapshot is the authoritative record for S07",
      "updated_at": "2026-11-28T20:26:00.503702+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "S07 reuses S03's governed_asset, revision, catalogue_entry and trace_link with their fixed kind vocabulary and tenancy conventions, and ships all 32 actions through S04's registry, ActionSpec derive and OpenAPI and MCP projection; the pack assumes those surfaces stay as the record declares them.",
      "code": "S07-A2",
      "created_at": "2026-11-28T20:26:00.657595+00:00",
      "id": "01a223d6-0e64-7fc5-ba5b-79bd4dd2b554",
      "impact": null,
      "kind": "assumption",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "held",
      "title": "S03 and S04 keep the surfaces S07 reuses",
      "updated_at": "2026-11-28T20:26:00.657595+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Dependencies

The record the section derives from, or an explicit absence.

```json
{
  "category": "project-registers",
  "count": 3,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The Requirements Catalog and the Data Entity/Data Component Catalog reuse S03's four tables, columns, constraints and tenancy verbatim rather than redefining them, and the Solution Concept Diagram treats S03's schema as the transaction boundary; a change to those surfaces invalidates the slice's schema requirements.",
      "code": "S07-D1",
      "created_at": "2026-11-28T20:26:00.875688+00:00",
      "id": "01a223d6-0f2f-7a6e-95c7-96e2dd90e525",
      "impact": null,
      "kind": "dependency",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "satisfied",
      "title": "S03 keeps governed_asset, revision, catalogue_entry and trace_link",
      "updated_at": "2026-11-28T20:26:00.875688+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The 32 actions (requirements.*, principles.*, decisions.*, catalogues.list|import, quality.score, search.query, trace_links.* and project_requests.*) are declared through the S04 ActionSpec derive and served as unversioned /api/<resource> routes; the action surface depends on the registry remaining the single write path.",
      "code": "S07-D2",
      "created_at": "2026-11-28T20:26:01.032553+00:00",
      "id": "01a223d6-0fcb-7cdc-89db-ca87f50b3805",
      "impact": null,
      "kind": "dependency",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "satisfied",
      "title": "S04 projects every S07 action through the registry",
      "updated_at": "2026-11-28T20:26:01.032553+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The Technology Standards Catalog fixes pg_trgm, the generated tsv with a literal english config and the LEAKPROOF provisioning in scripts/db-roles.sql; without the operators both GIN indexes are dead under FORCE RLS, so the search requirements depend on that provisioning.",
      "code": "S07-D3",
      "created_at": "2026-11-28T20:26:01.240082+00:00",
      "id": "01a223d6-10a3-7730-9e85-d6d0ad00d428",
      "impact": null,
      "kind": "dependency",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "PostgreSQL 18 carries pg_trgm and the LEAKPROOF operators",
      "updated_at": "2026-11-28T20:26:01.240082+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Benefits

The record the section derives from, or an explicit absence.

```json
{
  "category": "project-registers",
  "count": 3,
  "rows": [
    {
      "baseline_ref": null,
      "body": "D1 and G1 in the Driver/Goal/Objective Catalog put requirements, principles and decisions on one handler bound to a fixed kind at declaration; the Business Capability Map records the lifecycle capability as claimed built in the record, with the functional gate run not evidenced.",
      "code": "S07-B1",
      "created_at": "2026-11-28T20:26:01.451401+00:00",
      "id": "01a223d6-116e-7fd3-8595-46c3c498462d",
      "impact": null,
      "kind": "benefit",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "claimed",
      "title": "One governed_asset lifecycle replaces RM's 57 domain tables",
      "updated_at": "2026-11-28T20:26:01.451401+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "D2/G2 and R-05/R-06 give each mutation one revision with seq = version and a SHA-256 hash of JCS-canonical JSON, and requirements.compare diffs two revisions in Rust with acceptance matched by criterion id; the capability map records it as claimed built in the record, with the functional gate run not evidenced.",
      "code": "S07-B2",
      "created_at": "2026-11-28T20:26:01.60909+00:00",
      "id": "01a223d6-120c-7528-9557-a0527ce75a9b",
      "impact": null,
      "kind": "benefit",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "claimed",
      "title": "Every mutation leaves an immutable revision with a Rust field-level compare",
      "updated_at": "2026-11-28T20:26:01.60909+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "D4/G4 and R-10 target a 40-query eval over three ranked arms with recall@5 \u2265 0.75, MRR \u2265 0.60 and B \u2265 C, with pgvector only when the loss exceeds 0.05; no eval numbers are recorded at the snapshot, so the measurement benefit remains planned.",
      "code": "S07-B3",
      "created_at": "2026-11-28T20:26:02.123109+00:00",
      "id": "01a223d6-1416-7cca-aa20-876c3bbc3f78",
      "impact": null,
      "kind": "benefit",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "planned",
      "title": "A measured relevance baseline over 40 human-labelled queries",
      "updated_at": "2026-11-28T20:26:02.123109+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Changes

The record the section derives from, or an explicit absence.

```json
{
  "category": "project-registers",
  "count": 1,
  "rows": [
    {
      "baseline_ref": "01a223d6-1546-7646-8de8-4ca6b00cc038",
      "body": "The retrospective MSP/TOGAF/SAFe rework changed this project's record: its artefacts were re-versioned with documents and links, its register was written, and its schedule and cost baselines were taken. This change records that rework against the frozen scope baseline.",
      "code": "CH-S07-e7397f",
      "created_at": "2026-11-28T20:26:14.380228+00:00",
      "id": "01a223d6-43f2-7af4-8f41-f93079e7397f",
      "impact": null,
      "kind": "change",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {
        "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
        "impact": {
          "scope": "the retrospective rework's record acts"
        }
      },
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "approved",
      "title": "The retrospective rework of S07",
      "updated_at": "2026-11-28T20:26:14.817503+00:00",
      "version": 2
    }
  ],
  "source": "msp.json#/register_items"
}
```
