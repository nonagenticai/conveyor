---
document_id: "01a275af-8f47-745b-9af8-335275c2b2f8"
version: 1
title: "Delivery Contract — Message construction (the compiled prompt)"
project: "S21"
unit: "artefact:S21:delivery-contract:dbafe2a31c5b1d58"
category: "delivery-contract"
published_at: "2026-12-14T17:59:13.015543+00:00"
---

# Delivery Contract — Message construction (the compiled prompt)

## Commitments

This document is the governed delivery contract `artefact:S21:delivery-contract:dbafe2a31c5b1d58` in category `delivery-contract`, recorded under unit `artefact:S21:delivery-contract:dbafe2a31c5b1d58`. Its contract of record is `01a22b3b-ca3d-7d00-b894-d84a4c439d6a`, titled “Delivery Contract — S21 Message Construction (retrospective, 2026-11-28)”, at version 2 with status `live` and phase code `f`, held for project `01a1d039-0d32-71f6-bad4-81493c102060`. The record attributes the request to `01a1e607-17d9-77d3-98d3-a43a87c4633d` and the approval to `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-11-30T06:54:36.35039+00:00`, with creation at `2026-11-30T06:54:28.255099+00:00` and last update at `2026-11-30T06:54:36.35039+00:00`.

| Record field | Value |
|---|---|
| Category | `delivery-contract` |
| Natural key | `artefact:S21:delivery-contract:dbafe2a31c5b1d58` |
| Unit | `artefact:S21:delivery-contract:dbafe2a31c5b1d58` |
| Contract id | `01a22b3b-ca3d-7d00-b894-d84a4c439d6a` |
| Contract title | Delivery Contract — S21 Message Construction (retrospective, 2026-11-28) |
| Status | `live` |
| Version | 2 |
| Phase code | `f` |
| Project id | `01a1d039-0d32-71f6-bad4-81493c102060` |
| Requested by | `01a1e607-17d9-77d3-98d3-a43a87c4633d` |
| Approved by | `01a1e8a7-8b23-76a9-9114-aafb95f7a545` |
| Approved at | `2026-11-30T06:54:36.35039+00:00` |
| Created at | `2026-11-30T06:54:28.255099+00:00` |
| Updated at | `2026-11-30T06:54:36.35039+00:00` |

**Commitments.** S21 delivers message construction as product rows: the five tables and their migrations; the recipe, handoff, ladder, option and organisation-layer actions; the prompt, memory, knowledge and executor modules; and eleven build steps whose suites and receipts the plan names. It commits to one compiler for every source, one retrieval path outside any transaction, one executor dispatch point over a typed release anatomy, the compiled text never stored, budgets measured in characters with a refusal at the boundary, memory selection with its ids inside the hash, and a generated draft applying only through a decision that names it.

**Retrospective basis.** This contract is authored retrospectively for the tranche-9 rework. The build carried no contemporaneous contract in the snapshot, so the commitments are read from the slice plan and the record at the 2026-11-28 snapshot and are not presented as an agreement made before the build.

**Record evidence.** The verbatim records this section reads from are:

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a22b3b-ca3d-7d00-b894-d84a4c439d6a",
      "field": "commitments",
      "kind": "contract_field",
      "title": "commitments: S21 delivers message construction as product rows: the five tables and their migrations; the recipe, handoff, ladder, option and organisation-layer actions; the prompt, memory, knowledge and executor modules; and eleven build steps whose suites and receipts the plan names. It commits to one compiler for every source, one retrieval path outside any transaction, one executor dispatch point over a typed release anatomy, the compiled text never stored, budgets measured in characters with a refusal at the boundary, memory selection with its ids inside the hash, and a generated draft applying only through a decision that names it.",
      "value": "S21 delivers message construction as product rows: the five tables and their migrations; the recipe, handoff, ladder, option and organisation-layer actions; the prompt, memory, knowledge and executor modules; and eleven build steps whose suites and receipts the plan names. It commits to one compiler for every source, one retrieval path outside any transaction, one executor dispatch point over a typed release anatomy, the compiled text never stored, budgets measured in characters with a refusal at the boundary, memory selection with its ids inside the hash, and a generated draft applying only through a decision that names it."
    }
  ],
  "source": "computed:contract_field"
}
```

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approval_id": "01a22b3b-da00-7c0f-a643-772719008124",
      "approved_at": "2026-11-30T06:54:36.35039+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "2026-11-28",
        "approval": "The contract is approved under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The approving role is the Architecture Board and the accepting role is the SRO; the session that authored this pack is neither, so the record must carry the approver's own decision rather than an inference from silence. The project stays active, and this contract does not close it.",
        "commitments": "S21 delivers message construction as product rows: the five tables and their migrations; the recipe, handoff, ladder, option and organisation-layer actions; the prompt, memory, knowledge and executor modules; and eleven build steps whose suites and receipts the plan names. It commits to one compiler for every source, one retrieval path outside any transaction, one executor dispatch point over a typed release anatomy, the compiled text never stored, budgets measured in characters with a refusal at the boundary, memory selection with its ids inside the hash, and a generated draft applying only through a decision that names it.",
        "compliance": "Compliance is demonstrated by `acceptance/programme/S21.toml` and the plan's \u00a79 acceptance: a required source refusing by name before a model call, byte-identical compile on equal facts, the card's hash independence across tenants, the measured over-budget refusal, and the audit naming `(prompt_ref, prompt_sha256)`, with the pair itself still a design claim: no suite in the tree at 2026-11-28 asserts it (`crates/actions/tests/prompt_audits.rs` asserts `prompt_ref` only). Each build step adds its named suites \u2014 prompt_compile, prompt_catalogue, prompt_recipes, prompt_memory, prompt_knowledge, memory, executor_runtime, internal_agent_runtime, draft_apply, card_binding, run_memory, card_handoff, decision_ladder and organisation \u2014 with its receipt. The plan records the commands in their historical rbuild form; since the owner direction of 2026-11-20 the compile and lint verdict comes from the GitHub-hosted preflight and the PR's CI, and a filtered test is listed by exact name before it is run.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "`acceptance/programme/S21.toml` is the manifest of record: it carries the project's record checks and acceptance evidence and declares no closure checks, which is why the project stays active.",
        "retrospective": "This contract is authored retrospectively for the tranche-9 rework. The build carried no contemporaneous contract in the snapshot, so the commitments are read from the slice plan and the record at the 2026-11-28 snapshot and are not presented as an agreement made before the build."
      },
      "created_at": "2026-11-30T06:54:28.255099+00:00",
      "id": "01a22b3b-ca3d-7d00-b894-d84a4c439d6a",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery Contract \u2014 S21 Message Construction (retrospective, 2026-11-28)",
      "updated_at": "2026-11-30T06:54:36.35039+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Compliance method

Compliance is recorded for contract `01a22b3b-ca3d-7d00-b894-d84a4c439d6a` (version 2, status `live`, phase code `f`). The contract's compliance field and its supporting acceptance, manifest and instrument statements are set out below exactly as the live record holds them for the project `01a1d039-0d32-71f6-bad4-81493c102060`.

**Compliance.** Compliance is demonstrated by `acceptance/programme/S21.toml` and the plan's §9 acceptance: a required source refusing by name before a model call, byte-identical compile on equal facts, the card's hash independence across tenants, the measured over-budget refusal, and the audit naming `(prompt_ref, prompt_sha256)`, with the pair itself still a design claim: no suite in the tree at 2026-11-28 asserts it (`crates/actions/tests/prompt_audits.rs` asserts `prompt_ref` only). Each build step adds its named suites — prompt_compile, prompt_catalogue, prompt_recipes, prompt_memory, prompt_knowledge, memory, executor_runtime, internal_agent_runtime, draft_apply, card_binding, run_memory, card_handoff, decision_ladder and organisation — with its receipt. The plan records the commands in their historical rbuild form; since the owner direction of 2026-11-20 the compile and lint verdict comes from the GitHub-hosted preflight and the PR's CI, and a filtered test is listed by exact name before it is run.

**Acceptance snapshot.** 2026-11-28

**Manifest.** `acceptance/programme/S21.toml` is the manifest of record: it carries the project's record checks and acceptance evidence and declares no closure checks, which is why the project stays active.

The contract carries the category `delivery-contract` with natural key `artefact:S21:delivery-contract:dbafe2a31c5b1d58`; the compliance evidence above is the clause-by-clause record named by the contract, and any limitation stated inside it is reproduced verbatim rather than upgraded.

**Record evidence.** The verbatim records this section reads from are:

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a22b3b-ca3d-7d00-b894-d84a4c439d6a",
      "field": "compliance",
      "kind": "contract_field",
      "title": "compliance: Compliance is demonstrated by `acceptance/programme/S21.toml` and the plan's \u00a79 acceptance: a required source refusing by name before a model call, byte-identical compile on equal facts, the card's hash independence across tenants, the measured over-budget refusal, and the audit naming `(prompt_ref, prompt_sha256)`, with the pair itself still a design claim: no suite in the tree at 2026-11-28 asserts it (`crates/actions/tests/prompt_audits.rs` asserts `prompt_ref` only). Each build step adds its named suites \u2014 prompt_compile, prompt_catalogue, prompt_recipes, prompt_memory, prompt_knowledge, memory, executor_runtime, internal_agent_runtime, draft_apply, card_binding, run_memory, card_handoff, decision_ladder and organisation \u2014 with its receipt. The plan records the commands in their historical rbuild form; since the owner direction of 2026-11-20 the compile and lint verdict comes from the GitHub-hosted preflight and the PR's CI, and a filtered test is listed by exact name before it is run.",
      "value": "Compliance is demonstrated by `acceptance/programme/S21.toml` and the plan's \u00a79 acceptance: a required source refusing by name before a model call, byte-identical compile on equal facts, the card's hash independence across tenants, the measured over-budget refusal, and the audit naming `(prompt_ref, prompt_sha256)`, with the pair itself still a design claim: no suite in the tree at 2026-11-28 asserts it (`crates/actions/tests/prompt_audits.rs` asserts `prompt_ref` only). Each build step adds its named suites \u2014 prompt_compile, prompt_catalogue, prompt_recipes, prompt_memory, prompt_knowledge, memory, executor_runtime, internal_agent_runtime, draft_apply, card_binding, run_memory, card_handoff, decision_ladder and organisation \u2014 with its receipt. The plan records the commands in their historical rbuild form; since the owner direction of 2026-11-20 the compile and lint verdict comes from the GitHub-hosted preflight and the PR's CI, and a filtered test is listed by exact name before it is run."
    }
  ],
  "source": "computed:contract_field"
}
```

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approval_id": "01a22b3b-da00-7c0f-a643-772719008124",
      "approved_at": "2026-11-30T06:54:36.35039+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "2026-11-28",
        "approval": "The contract is approved under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The approving role is the Architecture Board and the accepting role is the SRO; the session that authored this pack is neither, so the record must carry the approver's own decision rather than an inference from silence. The project stays active, and this contract does not close it.",
        "commitments": "S21 delivers message construction as product rows: the five tables and their migrations; the recipe, handoff, ladder, option and organisation-layer actions; the prompt, memory, knowledge and executor modules; and eleven build steps whose suites and receipts the plan names. It commits to one compiler for every source, one retrieval path outside any transaction, one executor dispatch point over a typed release anatomy, the compiled text never stored, budgets measured in characters with a refusal at the boundary, memory selection with its ids inside the hash, and a generated draft applying only through a decision that names it.",
        "compliance": "Compliance is demonstrated by `acceptance/programme/S21.toml` and the plan's \u00a79 acceptance: a required source refusing by name before a model call, byte-identical compile on equal facts, the card's hash independence across tenants, the measured over-budget refusal, and the audit naming `(prompt_ref, prompt_sha256)`, with the pair itself still a design claim: no suite in the tree at 2026-11-28 asserts it (`crates/actions/tests/prompt_audits.rs` asserts `prompt_ref` only). Each build step adds its named suites \u2014 prompt_compile, prompt_catalogue, prompt_recipes, prompt_memory, prompt_knowledge, memory, executor_runtime, internal_agent_runtime, draft_apply, card_binding, run_memory, card_handoff, decision_ladder and organisation \u2014 with its receipt. The plan records the commands in their historical rbuild form; since the owner direction of 2026-11-20 the compile and lint verdict comes from the GitHub-hosted preflight and the PR's CI, and a filtered test is listed by exact name before it is run.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "`acceptance/programme/S21.toml` is the manifest of record: it carries the project's record checks and acceptance evidence and declares no closure checks, which is why the project stays active.",
        "retrospective": "This contract is authored retrospectively for the tranche-9 rework. The build carried no contemporaneous contract in the snapshot, so the commitments are read from the slice plan and the record at the 2026-11-28 snapshot and are not presented as an agreement made before the build."
      },
      "created_at": "2026-11-30T06:54:28.255099+00:00",
      "id": "01a22b3b-ca3d-7d00-b894-d84a4c439d6a",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery Contract \u2014 S21 Message Construction (retrospective, 2026-11-28)",
      "updated_at": "2026-11-30T06:54:36.35039+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Approval

The approval of contract `01a22b3b-ca3d-7d00-b894-d84a4c439d6a` is recorded in the contract's approval field and in its linked `contract_approval` row. The contract row shows `requested_by` `01a1e607-17d9-77d3-98d3-a43a87c4633d`, `approved_by` `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, `approved_at` `2026-11-30T06:54:36.35039+00:00`, `status` `live` and `version` 2.

**Approval.** The contract is approved under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The approving role is the Architecture Board and the accepting role is the SRO; the session that authored this pack is neither, so the record must carry the approver's own decision rather than an inference from silence. The project stays active, and this contract does not close it.

**Delegation reference.** `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`

The `contract_approval` record linked to this contract is `01a22b3b-da00-7c0f-a643-772719008124` — “approval 01a22b3b-da00-7c0f-a643-772719008124 — approved” — of kind `contract_approval` with status `approved`. It was requested by `01a1e607-17d9-77d3-98d3-a43a87c4633d` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-11-30T06:54:36.35039+00:00`.

The live contract row `01a22b3b-ca3d-7d00-b894-d84a4c439d6a` retains status `live` at version 2 under phase code `f` for project `01a1d039-0d32-71f6-bad4-81493c102060`; the approval record above is reproduced from the governance record without alteration.

**Record evidence.** The verbatim records this section reads from are:

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_at": "2026-11-30T06:54:36.35039+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "id": "01a22b3b-da00-7c0f-a643-772719008124",
      "kind": "contract_approval",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "approved",
      "title": "approval 01a22b3b-da00-7c0f-a643-772719008124 \u2014 approved"
    }
  ],
  "source": "computed:contract_approval"
}
```

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approval_id": "01a22b3b-da00-7c0f-a643-772719008124",
      "approved_at": "2026-11-30T06:54:36.35039+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "2026-11-28",
        "approval": "The contract is approved under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The approving role is the Architecture Board and the accepting role is the SRO; the session that authored this pack is neither, so the record must carry the approver's own decision rather than an inference from silence. The project stays active, and this contract does not close it.",
        "commitments": "S21 delivers message construction as product rows: the five tables and their migrations; the recipe, handoff, ladder, option and organisation-layer actions; the prompt, memory, knowledge and executor modules; and eleven build steps whose suites and receipts the plan names. It commits to one compiler for every source, one retrieval path outside any transaction, one executor dispatch point over a typed release anatomy, the compiled text never stored, budgets measured in characters with a refusal at the boundary, memory selection with its ids inside the hash, and a generated draft applying only through a decision that names it.",
        "compliance": "Compliance is demonstrated by `acceptance/programme/S21.toml` and the plan's \u00a79 acceptance: a required source refusing by name before a model call, byte-identical compile on equal facts, the card's hash independence across tenants, the measured over-budget refusal, and the audit naming `(prompt_ref, prompt_sha256)`, with the pair itself still a design claim: no suite in the tree at 2026-11-28 asserts it (`crates/actions/tests/prompt_audits.rs` asserts `prompt_ref` only). Each build step adds its named suites \u2014 prompt_compile, prompt_catalogue, prompt_recipes, prompt_memory, prompt_knowledge, memory, executor_runtime, internal_agent_runtime, draft_apply, card_binding, run_memory, card_handoff, decision_ladder and organisation \u2014 with its receipt. The plan records the commands in their historical rbuild form; since the owner direction of 2026-11-20 the compile and lint verdict comes from the GitHub-hosted preflight and the PR's CI, and a filtered test is listed by exact name before it is run.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "`acceptance/programme/S21.toml` is the manifest of record: it carries the project's record checks and acceptance evidence and declares no closure checks, which is why the project stays active.",
        "retrospective": "This contract is authored retrospectively for the tranche-9 rework. The build carried no contemporaneous contract in the snapshot, so the commitments are read from the slice plan and the record at the 2026-11-28 snapshot and are not presented as an agreement made before the build."
      },
      "created_at": "2026-11-30T06:54:28.255099+00:00",
      "id": "01a22b3b-ca3d-7d00-b894-d84a4c439d6a",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery Contract \u2014 S21 Message Construction (retrospective, 2026-11-28)",
      "updated_at": "2026-11-30T06:54:36.35039+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
